/**
 * Some of the texts, changed so that a cut at any length can leave half of an emoji: with an emoji at every second unit, with
 * halves of their own, and with characters that the port uses for halves (rust-api/src/js.rs). IDs and other short words stay.
 */
export function halved<T>(v: T, rnd: () => number): T {
  if (typeof v !== "string" || v === "" || !/[^!-~]|^.{60}/.test(v) || rnd() > 0.3) return v;
  const at = Math.floor(rnd() * (v.length + 1)), odd = rnd() < 0.5 ? "x" : "";
  const pieces = ["\ud83d", "\ude00", "\ude00\ud83d", "\ud83d\ud83d\ude00", "\u{10ffff}", "\u{10fc3d}", "\udbff", "\udfff", "\\ud83d"];
  const piece = pieces[Math.floor(rnd() * pieces.length)]!;
  return [v.slice(0, at) + piece + v.slice(at), v.slice(0, at) + piece + v.slice(at), odd + "😀".repeat(v.length), v + odd + "😀".repeat(700), v.slice(0, at), piece + v, v + piece][Math.floor(rnd() * 7)] as T;
}

// A seeded random source for the fuzz files.
export function source(seed: number) {
  // mulberry32: a plain multiplication loses bits above 2^53, and the sequence soon repeats.
  let s = (seed * 7919 + 17) | 0;
  const rnd = () => {
    s = (s + 0x6d2b79f5) | 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  for (let i = 0; i < 5; i++) rnd();
  return {
    rnd,
    chance: (p: number) => rnd() < p,
    int: (n: number) => Math.floor(rnd() * n),
    pick: <T>(a: readonly T[]): T => halved(a[Math.floor(rnd() * a.length)]!, rnd),
    some: <T>(a: readonly T[], p = 0.5): T[] => a.filter(() => rnd() < p),
    list: <T>(n: number, f: (i: number) => T): T[] => Array.from({ length: Math.floor(rnd() * (n + 1)) }, (_, i) => f(i)),
  };
}
