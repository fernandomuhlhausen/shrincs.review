// Follow-ups, word sets and similarity of one tree. usage: bun fu.ts <tree>
if (process.versions.bun !== "1.4.5") throw new Error("run this with Bun 1.4.5");
const R = "/srv/shrincs-port/port-a"; const C = await import(R + "/checker/src/index.ts");
let seed = 3; const rnd = () => { seed = (seed + 0x6d2b79f5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const pick = <X,>(a: X[]): X => a[Math.floor(rnd() * a.length)]!;
const i = process.argv[2], T = `/srv/shrincs-rust-oracle/trees/t${i}`, repo = C.loadRepo(T), leads = C.deriveFollowUps(repo), pol = C.followUpPolicy(C.loadPolicy(T));
const texts = [...leads.flatMap((l: any) => [l.title, l.question]), ...repo.findings.map((b: any) => b.finding.data.title), ...repo.tasks.map((t: any) => t.data.title)] as string[];
const ODD = ["", "a b", "ab cd", "ab cd ef", "ﬁeld naïve ﬀ", "Ⅳ½ ①②③", "ΑΣ ΣΑΣ", "İstanbul x yz", "ﬃ 𝔘nicode 😀😀😀", "日本語 テスト", "áb́c", "ǅ ß ẞ", "x­yz", "१२३ abc"];
const pairs = Array.from({ length: 40000 }, () => { let a = rnd() < .1 ? pick(ODD) : pick(texts), b = rnd() < .1 ? pick(ODD) : pick(texts); if (rnd() < .5) { const w = a.split(" "); if (rnd() < .7) w.splice(Math.floor(rnd() * w.length), 1); if (rnd() < .4) w.push(pick(ODD)); b = w.join(pick([" ", ", ", " "])); if (rnd() < .2) b = b.toUpperCase(); } return [a, b]; });
await Bun.write("fu.json", JSON.stringify({ leads, pol, pairs: pairs.map(([a, b]) => [a, b, C.normaliseText(a), [...C.tokens(a)], C.jaccard(C.tokens(a), C.tokens(b)), C.similar(a, b, pol)]) }));
console.log(leads.length, "leads,", pairs.filter(([a, b]) => C.similar(a, b, pol)).length, "similar"); process.exit(0);
