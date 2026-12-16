// For the fuzz files of part 8 (events, admin, autoreview).
import { halved } from "./random.ts";
export function rng(seed: number) {
  let s = seed * 7919 + 11;
  const rnd = () => { s = (s * 1103515245 + 12345) % 2147483648; return s / 2147483648; };
  const pick = <T,>(a: readonly T[]): T => halved(a[Math.floor(rnd() * a.length)]!, rnd);
  const chance = (p: number) => rnd() < p;
  return { rnd, pick, chance, int: (n: number) => Math.floor(rnd() * n) };
}
/** Wrong types and edge values. */
export const ODD: unknown[] = [null, "", 0, -1, 1.5, true, false, [], {}, "x", [1], { id: 1 }, "  ", 1e21, "é😀".repeat(200), "a b", "a\u0000b"];
/** A `Set` that the recorder can write as JSON: it stores what `toJSON` gives, as a real client's answer will arrive in Rust. */
export const jsonSet = <T,>(xs: Iterable<T>) => Object.assign(new Set(xs), { toJSON() { return [...(this as unknown as Set<T>)]; } });
