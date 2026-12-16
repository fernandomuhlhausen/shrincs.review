// `bun run package [-- options]`: build Lambda zips and the API host release tarball. See infra/host/README.md.
//   --version <v>          artifact version (default: short git SHA, `-dirty` if tracked files changed)
//   --lambdas-only         only dist/lambda/*
//   --host-only            only dist/api-host/*
//   --lambdas-dir <dir>    default infra/lambdas
//   --out <dir>            default dist
//   --external <pkg>       keep a package out of the Lambda bundles (repeatable, e.g. '@aws-sdk/*')
//   --bun-tgz <path>       local copy of the pinned @oven/bun-linux-aarch64 npm tarball (default: download)
//   --litestream <path>    local Litestream release asset (.tar.gz or bare binary), checked against pins.json
//   --download-litestream  download the pinned Litestream asset from its official release URL
//   --rust-api <path>      also pack the Rust Task API (arm64 binary built from this checkout) as bin/shrincs-api.
//                          The host still runs the TypeScript API: infra/docs/runbooks/rust-api-switch.md
import { join, resolve } from "node:path";
import { packageHost, loadPins } from "./host.ts";
import { packageLambdas } from "./lambdas.ts";
import { loadNodePin, packageTrain } from "./train.ts";
import { VERSION_RE, gitVersion } from "./util.ts";

export interface PackageArgs {
  version?: string;
  lambdasOnly: boolean;
  hostOnly: boolean;
  /** Only the merge-train release (ADR 5098). */
  trainOnly: boolean;
  lambdasDir?: string;
  out?: string;
  external: string[];
  bunTgz?: string;
  litestream?: string;
  downloadLitestream: boolean;
  rustApi?: string;
}

export function parseArgs(argv: string[]): PackageArgs {
  const a: PackageArgs = { lambdasOnly: false, hostOnly: false, trainOnly: false, external: [], downloadLitestream: false };
  for (let i = 0; i < argv.length; i++) {
    const k = argv[i] as string;
    const val = (): string => {
      const v = argv[++i];
      if (v === undefined || v.startsWith("--")) throw new Error(`${k} needs a value`);
      return v;
    };
    switch (k) {
      case "--version": a.version = val(); break;
      case "--lambdas-only": a.lambdasOnly = true; break;
      case "--host-only": a.hostOnly = true; break;
      case "--train-only": a.trainOnly = true; break;
      case "--lambdas-dir": a.lambdasDir = val(); break;
      case "--out": a.out = val(); break;
      case "--external": a.external.push(val()); break;
      case "--bun-tgz": a.bunTgz = val(); break;
      case "--litestream": a.litestream = val(); break;
      case "--download-litestream": a.downloadLitestream = true; break;
      case "--rust-api": a.rustApi = val(); break;
      case "--": break;
      default: throw new Error(`unknown option ${k}`);
    }
  }
  if ([a.lambdasOnly, a.hostOnly, a.trainOnly].filter(Boolean).length > 1) throw new Error("--lambdas-only, --host-only and --train-only are exclusive");
  if (a.rustApi && (a.lambdasOnly || a.trainOnly)) throw new Error("--rust-api belongs to the API host release");
  if (a.version !== undefined && !VERSION_RE.test(a.version)) throw new Error(`bad --version ${a.version}`);
  return a;
}

export async function main(argv: string[]): Promise<void> {
  const repoRoot = resolve(import.meta.dirname, "..", "..");
  const a = parseArgs(argv);
  const version = a.version ?? gitVersion(repoRoot);
  const out = resolve(a.out ?? join(repoRoot, "dist"));
  if (a.trainOnly) {
    await packageTrain({
      repoRoot, outDir: join(out, "merge-train"), version, bunPins: loadPins(join(repoRoot, "infra", "host", "pins.json")).bun,
      nodePin: loadNodePin(join(repoRoot, "infra", "train-host", "pins.json")), bunTgz: a.bunTgz, cacheDir: join(out, "cache"),
    });
    return;
  }
  if (!a.hostOnly) {
    packageLambdas({ repoRoot, lambdasDir: resolve(a.lambdasDir ?? join(repoRoot, "infra", "lambdas")), outDir: join(out, "lambda"), version, external: a.external });
  }
  if (!a.lambdasOnly) {
    await packageHost({
      repoRoot, outDir: join(out, "api-host"), version, pins: loadPins(join(repoRoot, "infra", "host", "pins.json")),
      bunTgz: a.bunTgz, litestream: a.litestream, downloadLitestream: a.downloadLitestream, rustApi: a.rustApi, cacheDir: join(out, "cache"),
    });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === resolve(import.meta.filename)) {
  main(process.argv.slice(2)).catch((e: unknown) => {
    console.error((e as Error).message);
    process.exit(1);
  });
}
