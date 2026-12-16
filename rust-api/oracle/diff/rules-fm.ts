// Front matter of real records, whole and damaged. usage: bun fm.ts <count> <seed>
import { createWriteStream, readFileSync } from "node:fs";
if (process.versions.bun !== "1.4.5") throw new Error("run this with Bun 1.4.5");
const R = "/srv/shrincs-port/port-a"; const C = await import(R + "/checker/src/index.ts");
let seed = Number(process.argv[3]); const rnd = () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const pick = <X,>(a: X[]): X => a[Math.floor(rnd() * a.length)]!, p = (x: number) => rnd() < x;
const T = "/srv/shrincs-rust-oracle/trees/t5/", repo = C.loadRepo(T);
const paths = [...repo.findings.flatMap((b: any) => [b.finding, ...b.reviews, ...b.decisions]), ...repo.nodes, ...pickN(repo.graveyard, 500), ...pickN(repo.tasks, 500), ...repo.leads, ...repo.pins, ...repo.reviews, ...repo.coverage, ...repo.people].map((r: any) => r.path);
function pickN(a: any[], n: number) { return Array.from({ length: n }, () => pick(a)); }
const VAL = [".nan", ".inf", "-.INF", "+.Inf", "1e999", "-.nan", "!!float .nan", "[1, .inf]", "{.nan: 1, .NaN: 2}", "{.inf: 1, +.inf: 2}", "\"\\uD83D\\uDE00\"", "'\\ud83d\\ude00'", "\\uD83D\\uDE00", "'\\U0001F600'", "'\\U0010F83D'", "[\"\\uD83D\\uDE00\", '\\ud83d\\ude00', \\uD83D, \"\\ud83d\"]", "~", "Null", "012", "+1", "1.", ".5", "0x1F", "0o17", "1e3", "1_0", "-", "- a", "? a", "@a", "`a", "%a", "a: b", "|", ">", "|+", "|-", ">2", "\"a\\x41\\u00e9\\/\\n\"", "\"a\\qb\"", "'it''s'", "\"a\" b", "[a, b]", "[a, b", "[a,, b]", "[a: 1]", "[]", "{a: 1}", "{a: 1, a: 2}", "{a, b}", "&x a", "*x", "!!str 5", "!foo 5", "!!int \"5\"", ",a", "]a", "a]", "a, b", "a\tb", "\ta", "a #c", "a#c", "#c", "", "---", "...", "\"multi\n  line\"", "'multi\n\n  line'", "plain\n  more\n  # c\n  text", "\u00e9\u2028x", "\"\\ud83d\\ude00\"", "\"\\ud83d\"", "\"x\\\\ud83d \\uDE00\"", "[\"\\ude00\\ud83d\", '\\ud83d', \\uD83D]", "\"\\udbff\\udfff\"", "\u{10ffff}", "\ud83d\ude00", "a:b", "a:", ":a", "::", "-a", "?a", "true", "\"", "'", "a\u0085b", "\u00a0", "<<", "-0", "-1.50", "00", "{}", "{a: [1, {b: c}]}", "[\"a: b\", c]", "!!str", "! a", "\"a\\\n  b\"", "|\n  x\n  y\n", ">\n  x\n  y\n\n  z\n", "|2\n    x\n"];
const CH = [":", " ", "\t", "\n", "-", "#", "'", "\"", "[", "]", "{", "}", "&", "*", "!", "|", ">", ",", "?", "  ", "\n  ", "\r", "\u200b", "a", "1", ": ", " #", "\n\n", "\\", "%", "@", "<<: ", "\n---\n", "\n...\n"];
function damage(t: string): string {
  const lines = t.split("\n"), end = lines.indexOf("---", 1), at = () => 1 + Math.floor(rnd() * Math.max(1, end - 1));
  for (let k = pick([1, 1, 1, 2, 3]); k > 0; k--) { const i = at(), l = lines[i] ?? "";
    switch (Math.floor(rnd() * 9)) {
      case 0: lines.splice(i, 0, l); break; // a repeated line
      case 1: lines.splice(i, 1); break;
      case 2: case 3: case 4: lines[i] = l.replace(/^(\s*(?:- )?[A-Za-z_]+:)(.*)$/, (_: string, a: string) => a + " " + pick(VAL)); break;
      case 5: lines[i] = (p(.5) ? " " : "  ") + l; break;
      case 6: lines[i] = l.replace(/^ /, ""); break;
      case 7: { const c = Math.floor(rnd() * (l.length + 1)); lines[i] = l.slice(0, c) + pick(CH) + l.slice(c + (p(.3) ? 1 : 0)); break; }
      case 8: lines.splice(i, 0, pick(["1: x", "\"1\": y", "true: 1", "null: 1", "? a\n: b", "# c", "", "   ", "- x", "x", "é: 1", "\"id\": 2", "a b: 1", "a: {b: 1, 3: 2}", "z:\n  - 1\n  -   2", "z:\n- a: 1\n  b: 2\n- c", "z: - 1", "z :  1", "\tz: 1", "[a]: 1", "{a: 1}: 2", "z:1", "'q r': 1"])); break;
    } }
  return lines.join("\n");
}
const SMALL = ["---\nid: A\npins:\n  - pin: P\n    lines: 1-2\n  - pin: Q\nt: \"x\"\n---\n", "---\nid: \"A\"\na:\n  m: x\n  n: 1\nauthors: [1, 2]\n---\n", "---\nt: >\n  one\n  two\nq: |\n  a\n  b\nz: end\n---\n"];
const w = createWriteStream("fm.jsonl"), counts: Record<string, number> = {};
for (let i = 0; i < Number(process.argv[2]); i++) {
  const path = i < paths.length && process.argv[4] === "all" ? paths[i] : pick(paths), raw = process.argv[4] === "small" ? pick(SMALL) : readFileSync(T + path, "utf8"), end = raw.indexOf("\n---", 4); let t = raw.slice(0, end + 4) + pick(["", "\n", "\nbody\r\nx\n", " \nb", "x\nb"]); if (p(.95)) t = damage(t); if (p(.02)) t = t.replace(/\n/g, "\r\n"); if (p(.01)) t = pick(["", "---", "---\n---", "---\n\n---\n", "---\n- a\n---\n", "\ufeff" + t, "---\nx\n---"]);
  let out: any; try { out = C.parseFrontMatter(t, "P"); } catch (e: any) { out = { error: e.message.replace(/(invalid YAML): .*/s, "$1") }; }
  const key = out.error ?? "ok"; counts[key] = (counts[key] ?? 0) + 1; w.write(JSON.stringify([t, out]) + "\n");
}
w.end(); await new Promise((ok) => w.on("finish", ok)); console.log(counts); process.exit(0);
