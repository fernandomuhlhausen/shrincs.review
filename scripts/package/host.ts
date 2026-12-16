// API host release artifact: dist/api-host/api-host-<version>.tar.gz (+ .sha256, manifest.json).
// Layout inside the tarball (top directory api-host-<version>/):
//   bin/bun, bin/litestream            pinned binaries (infra/host/pins.json)
//   app/server.js                      `bun build --target bun api/src/server.ts`
//   app/read-worker.js                 `bun build --target bun api/src/read-worker.ts`, loaded by server.js from beside itself
//   app/hostctl.js                     `bun build --target bun infra/host/src/hostctl.ts` (secrets, snapshot, export)
//   content/                           the git-tracked files the API reads at run time, all mode 0644 (CONTENT_ROOT; ADR 5010)
//   host/                              install.sh, systemd units, litestream template, README, pins, api.env.sample
// Only with `rustApi` (ADR 5099; without it the tarball is the same, byte for byte, as if the option did not exist):
//   bin/shrincs-api, host/rust/        the Rust Task API and the command that switches to it
//   release.json, SHA256SUMS
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { readTar, createTarGz, type TarEntry } from "./tar.ts";
import { bunBuild, run, sha256Hex, sha512B64 } from "./util.ts";

export interface HostPins {
  bun: { version: string; tarball: string; integrity: string; tarball_sha256?: string; binary_path: string; binary_sha256: string };
  litestream: { version: string; asset: string; url: string; sha256: string; binary_name: string };
}

export const HEX64 = /^[0-9a-f]{64}$/;

export function loadPins(path: string): HostPins {
  return JSON.parse(readFileSync(path, "utf8")) as HostPins;
}

/** Verify the npm tarball against the pinned SRI integrity and return the verified bun binary. */
export function bunFromNpmTarball(tgz: Uint8Array, pins: HostPins["bun"]): Buffer {
  const [algo, want] = pins.integrity.split("-", 2) as [string, string];
  if (algo !== "sha512" || !want) throw new Error(`unsupported integrity format in pins: ${pins.integrity}`);
  const got = sha512B64(tgz);
  if (got !== want) throw new Error(`REFUSING: bun npm tarball integrity mismatch (want sha512-${want}, got sha512-${got})`);
  if (pins.tarball_sha256 && sha256Hex(tgz) !== pins.tarball_sha256) throw new Error("REFUSING: bun npm tarball sha256 mismatch");
  const entry = readTar(tgz).find((f) => f.name === pins.binary_path && f.type === "0");
  if (!entry) throw new Error(`bun tarball has no ${pins.binary_path}`);
  if (!HEX64.test(pins.binary_sha256) || sha256Hex(entry.data) !== pins.binary_sha256) throw new Error(`REFUSING: bun binary sha256 mismatch (got ${sha256Hex(entry.data)})`);
  return entry.data;
}

/** Verify the Litestream download (tar.gz or raw binary) against the pin and return the binary. */
export function litestreamFrom(file: Uint8Array, pins: HostPins["litestream"]): Buffer {
  if (!HEX64.test(pins.sha256)) {
    throw new Error(`REFUSING: litestream sha256 pin is "${pins.sha256}". Confirm the digest of ${pins.asset} against the upstream release checksums and set it in infra/host/pins.json.`);
  }
  const got = sha256Hex(file);
  if (got !== pins.sha256) throw new Error(`REFUSING: litestream sha256 mismatch (pinned ${pins.sha256}, got ${got})`);
  const buf = Buffer.from(file);
  if (buf[0] === 0x7f && buf.subarray(1, 4).toString("latin1") === "ELF") return buf;
  if (buf[0] === 0x1f && buf[1] === 0x8b) {
    const entry = readTar(buf).find((f) => f.type === "0" && basename(f.name) === pins.binary_name);
    if (!entry) throw new Error(`litestream archive has no ${pins.binary_name}`);
    return entry.data;
  }
  throw new Error("litestream input must be the release .tar.gz or the bare ELF binary");
}

async function download(url: string, cacheDir: string): Promise<Buffer> {
  const cached = join(cacheDir, basename(new URL(url).pathname));
  if (existsSync(cached)) return readFileSync(cached);
  const res = await fetch(url, { redirect: "follow" });
  if (!res.ok) throw new Error(`download ${url}: HTTP ${res.status}`);
  const buf = Buffer.from(await res.arrayBuffer());
  mkdirSync(cacheDir, { recursive: true });
  writeFileSync(cached, buf);
  return buf;
}

/** What an ELF program is for: class (32 or 64 bit), byte order and machine (183 = aarch64). Null when the bytes are no ELF program. */
function elfTarget(b: Buffer): string | null {
  if (b.length < 20 || b[0] !== 0x7f || b.subarray(1, 4).toString("latin1") !== "ELF") return null;
  const [bits, order] = [b[4], b[5]];
  if ((bits !== 1 && bits !== 2) || (order !== 1 && order !== 2)) return null;
  const word = (at: number) => order === 1 ? b.readUInt16LE(at) : b.readUInt16BE(at);
  const type = word(16);
  // ET_EXEC or ET_DYN, not an object file or a core dump.
  return type === 2 || type === 3 ? `class ${bits}, data ${order}, machine ${word(18)}` : null;
}

/** The Rust API binary, refused when it is no program for the machine the release's Bun is for. */
export function rustApiFrom(file: Buffer, bun: Buffer): Buffer {
  const target = elfTarget(file);
  if (target === null) throw new Error("REFUSING: --rust-api is not an ELF program");
  if (target !== elfTarget(bun)) throw new Error(`REFUSING: --rust-api is for another machine than bin/bun (ELF ${target}, want ${elfTarget(bun)})`);
  return file;
}

/** The SQL of each migration: the template literals of `MIGRATIONS` in api/src/db.ts, or the raw strings of rust-api/src/migrations.rs. */
export function migrationSql(source: string, language: "ts" | "rust"): string[] {
  const list = /const MIGRATIONS\b[^=]*=\s*&?\[\n([\s\S]*?)\n\];/.exec(source)?.[1];
  if (!list) throw new Error(`cannot find MIGRATIONS in the ${language} source`);
  // Literals begin at the start of a line; comments between them also hold backticks.
  return [...list.matchAll(language === "ts" ? /^ {2}`([^`]*)`,/gm : /^ {2}r#"([\s\S]*?)"#,/gm)].map((m) => m[1] as string);
}

/** The number in `MIGRATIONS_MARK` of rust-api/src/main.rs, or null when the binary has none. */
export function knownMigrations(binary: Buffer): number | null {
  const mark = "shrincs-api:migrations=", at = binary.indexOf(mark);
  const n = /^(\d{3});$/.exec(at < 0 ? "" : binary.toString("latin1", at + mark.length, at + mark.length + 4))?.[1];
  return n === undefined ? null : Number(n);
}

/** Both servers use one database: a schema that only one of them knows would break the way back. */
function requireSameMigrations(repoRoot: string, binary: Buffer): void {
  const ts = migrationSql(readFileSync(join(repoRoot, "api", "src", "db.ts"), "utf8"), "ts");
  const rust = migrationSql(readFileSync(join(repoRoot, "rust-api", "src", "migrations.rs"), "utf8"), "rust");
  if (ts.length === 0 || JSON.stringify(ts) !== JSON.stringify(rust)) {
    throw new Error(`REFUSING: the database migrations of api/ (${ts.length}) and rust-api/ (${rust.length}) differ. Port them first (rust-api/src/migrations.rs).`);
  }
  const missing = rust.findIndex((sql) => !binary.includes(sql));
  if (missing >= 0) throw new Error(`REFUSING: --rust-api lacks database migration ${missing + 1} of this checkout. Build it again.`);
  // One more would change the database for the TypeScript API of this release too.
  const known = knownMigrations(binary);
  if (known !== rust.length) throw new Error(`REFUSING: --rust-api knows ${known ?? "an unknown number of"} database migrations, this checkout has ${rust.length}. Build it from this checkout.`);
}

function walkFiles(dir: string, prefix = ""): string[] {
  const out: string[] = [];
  for (const n of readdirSync(dir).sort()) {
    const abs = join(dir, n);
    if (statSync(abs).isDirectory()) out.push(...walkFiles(abs, `${prefix}${n}/`));
    else out.push(`${prefix}${n}`);
  }
  return out;
}

export interface HostBuildOptions {
  repoRoot: string;
  outDir: string;
  version: string;
  pins: HostPins;
  /** Local copy of the bun npm tarball (otherwise downloaded from pins.bun.tarball). */
  bunTgz?: string;
  /** Local Litestream release asset (otherwise downloaded only if downloadLitestream). */
  litestream?: string;
  downloadLitestream?: boolean;
  /** The Rust Task API, built for the host from this checkout. Adds bin/shrincs-api and host/rust/ (ADR 5099). */
  rustApi?: string;
  cacheDir?: string;
  log?: (s: string) => void;
}

export interface HostManifest {
  schema: "shrincs-api-host-manifest/1";
  version: string;
  git_commit: string;
  artifact: string;
  sha256: string;
  bytes: number;
  bun_version: string;
  litestream_version: string;
  files: number;
  /** Only in a release with the Rust API. */
  rust_api_sha256?: string;
}

export async function packageHost(o: HostBuildOptions): Promise<HostManifest> {
  const log = o.log ?? ((s: string) => console.log(s));
  const cacheDir = o.cacheDir ?? join(o.repoRoot, "dist", "cache");
  const top = `api-host-${o.version}`;
  const entries: TarEntry[] = [];
  const add = (path: string, data: Uint8Array, mode = 0o644) => entries.push({ name: `${top}/${path}`, data, mode });

  // Binaries first: a refused pin should fail before the (slower) builds.
  const tgz = o.bunTgz ? readFileSync(o.bunTgz) : await download(o.pins.bun.tarball, cacheDir);
  const bun = bunFromNpmTarball(tgz, o.pins.bun);
  add("bin/bun", bun, 0o755);
  let lsFile: Buffer;
  if (o.litestream) lsFile = readFileSync(o.litestream);
  else if (o.downloadLitestream) lsFile = await download(o.pins.litestream.url, cacheDir);
  else throw new Error("REFUSING: no Litestream binary. Pass --litestream <path to the release asset> or --download-litestream.");
  add("bin/litestream", litestreamFrom(lsFile, o.pins.litestream), 0o755);
  let rustSha: string | undefined;
  if (o.rustApi) {
    const rust = rustApiFrom(readFileSync(o.rustApi), bun);
    requireSameMigrations(o.repoRoot, rust);
    rustSha = sha256Hex(rust);
    add("bin/shrincs-api", rust, 0o755);
  }

  const work = mkdtempSync(join(tmpdir(), "shrincs-host-"));
  try {
    bunBuild("api/src/server.ts", join(work, "server.js"), o.repoRoot, { target: "bun" });
    bunBuild("infra/host/src/hostctl.ts", join(work, "hostctl.js"), o.repoRoot, { target: "bun" });
    bunBuild("api/src/read-worker.ts", join(work, "read-worker.js"), o.repoRoot, { target: "bun" });
    add("app/server.js", readFileSync(join(work, "server.js")));
    add("app/read-worker.js", readFileSync(join(work, "read-worker.js")));
    add("app/hostctl.js", readFileSync(join(work, "hostctl.js")));
  } finally {
    rmSync(work, { recursive: true, force: true });
  }

  // Runtime content: strict allowlist of paths read by loadRepo(), server.ts, mcp/, and hostctl.ts (ADR 5010).
  // Excludes site/, infra/, tests/, docs/, and untrusted executable crosstest harnesses; forces 0o644 on all content.
  const isRuntimeContent = (rel: string): boolean => {
    if (rel === "AGENTS.md") return true;
    if (/^(?:config|policy|governance|protocol|baseline|tasks|findings|reviews|decisions|leads|graveyard|graph|web|people|notices)\//.test(rel)) return true;
    if (/^explainer\/modules\/[^/]+\.md$/.test(rel) || /^proofs\/registry\/[^/]+\.md$/.test(rel)) return true;
    if (/^crosstest\/vectors\/TVS-[^/]+\.md$/.test(rel) || /^crosstest\/adapters\/ADP-[^/]+\/ADP-[^/]+\.md$/.test(rel)) return true;
    return false;
  };
  const tracked = run("git", ["ls-files", "-z"], o.repoRoot).split("\0").filter(Boolean).sort();
  for (const rel of tracked) {
    if (!isRuntimeContent(rel)) continue;
    const abs = join(o.repoRoot, rel);
    if (!existsSync(abs) || lstatSync(abs).isSymbolicLink() || !statSync(abs).isFile()) continue; // deleted, symlink, or submodule
    add(`content/${rel}`, readFileSync(abs), 0o644);
  }

  const hostDir = join(o.repoRoot, "infra", "host");
  for (const rel of walkFiles(hostDir)) {
    if (rel.startsWith("src/")) continue; // bundled into app/hostctl.js
    if (rel.startsWith("rust/") && !rustSha) continue;
    add(`host/${rel}`, readFileSync(join(hostDir, rel)), rel.endsWith(".sh") ? 0o755 : 0o644);
  }

  const commit = run("git", ["rev-parse", "HEAD"], o.repoRoot).trim();
  // git_commit_date: the API boots from synced main content only when it is newer than this (ADR 0031).
  const commitDate = run("git", ["show", "-s", "--format=%cI", "HEAD"], o.repoRoot).trim();
  const release = { schema: "shrincs-api-host-release/1", version: o.version, git_commit: commit, git_commit_date: commitDate, bun: o.pins.bun.version, litestream: o.pins.litestream.version, ...(rustSha ? { rust_api_sha256: rustSha } : {}) };
  add("release.json", Buffer.from(`${JSON.stringify(release, null, 2)}\n`));
  const sums = [...entries]
    .sort((a, b) => (a.name < b.name ? -1 : 1))
    .map((e) => `${sha256Hex(e.data ?? new Uint8Array())}  ${e.name.slice(top.length + 1)}`)
    .join("\n");
  add("SHA256SUMS", Buffer.from(`${sums}\n`));

  // Directory entries so extraction yields sane modes.
  const dirs = new Set<string>();
  for (const e of entries) {
    const parts = e.name.split("/");
    for (let i = 1; i < parts.length; i++) dirs.add(`${parts.slice(0, i).join("/")}/`);
  }
  for (const d of dirs) entries.push({ name: d, mode: 0o755 });

  const tar = createTarGz(entries);
  mkdirSync(o.outDir, { recursive: true });
  const artifact = `${top}.tar.gz`;
  writeFileSync(join(o.outDir, artifact), tar);
  const sha = sha256Hex(tar);
  writeFileSync(join(o.outDir, `${artifact}.sha256`), `${sha}  ${artifact}\n`);
  const manifest: HostManifest = {
    schema: "shrincs-api-host-manifest/1", version: o.version, git_commit: commit, artifact, sha256: sha, bytes: tar.length,
    bun_version: o.pins.bun.version, litestream_version: o.pins.litestream.version, files: entries.length - dirs.size,
    ...(rustSha ? { rust_api_sha256: rustSha } : {}),
  };
  writeFileSync(join(o.outDir, "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
  log(`api-host ${artifact}  sha256=${sha}  bytes=${tar.length}`);
  return manifest;
}
