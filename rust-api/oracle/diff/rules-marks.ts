// validateRecord on real records in which numbers that JSON does not have (`.nan`, `.inf`, `1e999`) and nulls take the place of
// values: the parser must tell them apart. usage: bun rules-marks.ts <checkout> <tree> <count> <seed> <out>
import { createWriteStream, readFileSync } from "node:fs";
if (process.versions.bun !== "1.4.5") throw new Error("run this with Bun 1.4.5");
const [R, T, count, seedText, out] = process.argv.slice(2) as string[]; const C = await import(R + "/checker/src/index.ts"); const S = await import(R + "/checker/src/schema.ts");
let seed = Number(seedText); const rnd = () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const pick = <X,>(a: X[]): X => a[Math.floor(rnd() * a.length)]!, repo = C.loadRepo(T) as any, few = (a: any[], n: number) => Array.from({ length: n }, () => pick(a));
const by: [string, any][] = [
  ...few(repo.findings, 300).map((b: any) => ["finding", b.finding]), ...few(repo.findings.flatMap((b: any) => b.reviews), 300).map((r: any) => ["review", r]), ...few(repo.graveyard, 200).map((r: any) => ["graveyard", r]),
  ...few(repo.tasks, 200).map((r: any) => ["task", r]), ...repo.pins.map((r: any) => ["baseline-pin", r]), ...few(repo.coverage, 100).map((r: any) => ["coverage", r]), ...few(repo.nodes, 400).map((r: any) => [S.nodeKindOf(r.path), r]),
] as [string, any][];
const VAL = [".nan", ".NaN", ".inf", "-.inf", "+.INF", "1e999", "-1e999", "!!float .nan", "~", "", "null", "\".nan\"", "0.5", "[.nan]", "[1, .inf]", "{a: .inf}", "{\"1\": .nan, \"2\": 1}", "{.nan: 1}", "{\"1\": .inf}"];
const w = createWriteStream(out!); let marked = 0;
for (let i = 0; i < Number(count); i++) {
  const [kind, rec] = pick(by), raw = readFileSync(`${T}/${rec.path}`, "utf8"), lines = raw.slice(0, raw.indexOf("\n---", 4)).split("\n");
  for (let n = 1 + Math.floor(rnd() * 3); n > 0; n--) {
    const at = 1 + Math.floor(rnd() * (lines.length - 1));
    if (rnd() < .6) lines[at] = lines[at]!.replace(/^(\s*(?:- )?[A-Za-z_]+:)(.*)$/, (_, a: string) => `${a} ${pick(VAL)}`);
    else { const known = Object.keys(S.schemaFor(kind)).filter((k) => !lines.some((l) => l.startsWith(`${k}:`))); if (known.length) lines.push(`${pick(known)}: ${pick(VAL)}`); }
  }
  const text = `${lines.join("\n")}\n---\nb\n`; let got: unknown;
  try { const { data } = C.parseFrontMatter(text, rec.path); got = C.validateRecord(kind, { path: rec.path, data, body: "" }); if (/\.(nan|inf)|e999/i.test(text)) marked++; } catch { got = "refused"; }
  w.write(JSON.stringify([kind, rec.path, text, got]) + "\n");
}
w.end(); await new Promise((ok) => w.on("finish", ok)); console.log(count, "drafts,", marked, "parsed with such numbers"); process.exit(0);
