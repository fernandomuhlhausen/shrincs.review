// Quotation limits on random quotes, attributions and pins. usage: bun quotes.ts <count> <seed>
if (process.versions.bun !== "1.4.5") throw new Error("run this with Bun 1.4.5");
const R = "/srv/shrincs-port/port-a"; const C = await import(R + "/checker/src/index.ts"), L = await import(R + "/checker/src/lint-quotes.ts");
let seed = Number(process.argv[3]); const rnd = () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const pick = <X,>(a: X[]): X => a[Math.floor(rnd() * a.length)]!, p = (x: number) => rnd() < x;
const policy = C.loadPolicy(R).quotes, SHA = ["a".repeat(40), "b".repeat(40), "a".repeat(39) + "c", "0123456789abcdef".repeat(2) + "01234567"], FILES = ["src/a.cpp", "LICENSE", "doc/b c.md", "x.(y).md", "toString", "é.md", "a%zz"];
const LICENSES = ["MIT", "CC0-1.0 OR MIT", "BSD-3-Clause", "none", "No license stated", "CC-BY-4.0", "GPL-3.0", "Apache-2.0", "CC0-1.0"];
const rows: string[] = [], rules: Record<string, number> = {};
for (let i = 0; i < Number(process.argv[2]); i++) {
  const pins = Array.from({ length: Math.floor(rnd() * 4) }, (_, k) => ({ id: `PIN-R1-${k}`, commit: pick(SHA), license: pick(LICENSES), paths: Object.fromEntries(FILES.filter(() => p(.5)).map((f) => [f, "unverified"])), ...(p(.5) ? { license_paths: FILES.filter(() => p(.4)) } : {}) }));
  const one = () => {
    const sha = pick(SHA).slice(0, pick([7, 12, 40, 40, 6])), f = pick(FILES), g = p(.8) ? f : pick(FILES), tail = pick(["", ".", ",", ";:", ")", ">", "#L1-L2", "?x"]);
    const stated = p(.7) ? ` Licensed as stated in that document: ${pick(["", "`"])}${pick(LICENSES)}${pick(["", "`", ".", "`.", " .", ". More text.", ".x", "  "])}` : "";
    const a = pick([`Quoted from \`o/r\` at commit \`${sha}\`, \`${f}\`, \`1-2\`.`, `Quoted from \`o/r\` \`${sha}\` \` ${f} \` (https://github.com/o/r/blob/${sha}/${p(.5) ? encodeURI(g) : g}${tail})`, `quoted from https://github.com/o/r/blob/${sha}/${encodeURIComponent(g)}${tail} and`, `Quoted from ${sha}`, "Quoted from a page", "Text, licensed under CC BY 4.0.", "not an attribution"]) + stated;
    const words = "word ".repeat(pick([3, 20, 30, 60, 90, 160, 320])).trim();
    return p(.8) ? `> ${words}\n${pick(["", ">\n> ", "\n"])}${a}\n` : `\`\`\`\n${words}\n\`\`\`\n${a}\n`;
  };
  const body = Array.from({ length: 1 + Math.floor(rnd() * 3) }, one).join(pick(["\n", "\ntext\n\n"])), issues = L.lintQuotes(body, "x.md", pins as any, policy);
  for (const x of issues) rules[x.rule + (x.message.includes("no pin record") ? " unpinned" : "")] = (rules[x.rule + (x.message.includes("no pin record") ? " unpinned" : "")] ?? 0) + 1;
  rows.push(JSON.stringify([body, pins, issues]));
}
await Bun.write("quotes.jsonl", JSON.stringify(policy) + "\n" + rows.join("\n")); console.log(rules); process.exit(0);
