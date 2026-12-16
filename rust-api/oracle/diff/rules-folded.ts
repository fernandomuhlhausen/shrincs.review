// Patterns of knowledge-web.ts and points.ts against real and random texts. usage: bun folded.ts
if (process.versions.bun !== "1.4.5") throw new Error("run this with Bun 1.4.5");
const R = "/srv/shrincs-port/port-a", OUT = "/srv/shrincs-port/diff-a";
const { readFileSync } = require("node:fs"); const C = await import(R + "/checker/src/index.ts");
const src = readFileSync(R + "/checker/src/knowledge-web.ts", "utf8").split("\n").slice(60, 855).join("\n") + readFileSync(R + "/checker/src/points.ts", "utf8").split("\n").slice(105, 166).join("\n");
const res = new Map<string, RegExp>(); for (const m of src.matchAll(/(?<![\w/*])\/((?:\\.|\[(?:\\.|[^\]\n])*\]|[^\/\n\\\[*])(?:\\.|\[(?:\\.|[^\]\n])*\]|[^\/\n\\\[])*)\/([gi]*)(?=[.;)\s,])/g)) { try { res.set(m[0], new RegExp(m[1]!, m[2])); } catch {} }
let seed = 9; const rnd = () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const pick = <X,>(a: X[]): X => a[Math.floor(rnd() * a.length)]!;
const repo = C.loadRepo("/srv/shrincs-rust-oracle/trees/t5"), texts = new Set<string>([""]);
for (const r of [...repo.findings.map((b: any) => b.finding), ...repo.nodes, ...repo.graveyard, ...repo.tasks, ...repo.leads]) { const d = r.data as any; for (const t of [d.title, d.summary, d.claim, ...(d.targets ?? []), ...(d.pins ?? []).flatMap((p: any) => [p.path, p.symbol, `${p.pin} ${p.path ?? ""} ${p.symbol ?? ""}`.toLowerCase()])]) if (typeof t === "string") texts.add(t); }
const words = [...new Set([...res.values()].flatMap((r) => r.source.replace(/\\\//g, "/").replace(/\\[bsd]/g, " ").split(/[^A-Za-z0-9_\/.+-]+/)).filter((w) => w.length > 1))];
const SEP = [" ", " ", "\u0085", "﻿", " ", "　", "ſ", "K", "ı", "é", "", "", "", "-", "_", "/", ".", "\n", "\"", "😀", "(", "`", "0", "x", "S", "?", "+", ":", "https://shrincs.review/", "shrincsnet/", "net", "ne", "n"];
const real = [...texts]; for (let i = 0; i < 60000; i++) { let t = ""; for (let k = 1 + Math.floor(rnd() * 6); k > 0; k--) { let w = rnd() < .8 ? pick(words) : pick(real).slice(0, 60); if (rnd() < .2) w = w.toUpperCase(); if (rnd() < .06) w = w.replace(/s/, "ſ").replace(/k/i, "K"); t += pick(SEP) + w + pick(SEP); } texts.add(t); }
const all = [...texts].filter((t) => !/[\ud800-\udfff]/.test(t.replace(/[\ud800-\udbff][\udc00-\udfff]/g, "")));
const low = (s: string) => s.replace(/[A-Z]/g, (c) => c.toLowerCase());
await Bun.write(OUT + "/folded.json", JSON.stringify({ texts: all, res: [...res].filter(([, r]) => r.flags.includes("i") || !/[A-Z]/.test(r.source.replace(/\\./g, ""))).map(([k, r]) => { const lower = !r.flags.includes("i"); const hits: number[] = [], strips: [number, string][] = []; all.forEach((t, i) => { r.lastIndex = 0; if (r.test(lower ? low(t) : t)) { hits.push(i); if (r.flags.includes("g")) strips.push([i, low(t.replace(r, " "))]); } }); return { k, source: r.source, hits, strips }; }) }));
console.log(all.length, real.length, res.size, [...res.keys()].map((k) => k.slice(0, 40)));
process.exit(0);
