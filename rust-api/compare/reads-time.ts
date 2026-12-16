// Milliseconds per route of one server, made new each time: past the 15 s cache and the 2 s memo of the live status.
//   bun rust-api/compare/reads-time.ts URL DB_PATH [ROUNDS]      (the server runs on the real clock)
import { DatabaseSync } from "node:sqlite";
import { signInternal } from "../../checker/src/internal-hmac.ts";
const [url, path, rounds = "4"] = process.argv.slice(2) as [string, string, string?];
const db = new DatabaseSync(path, { readOnly: true }), q = (s: string) => (db.prepare(s).all() as Record<string, string>[]).map((r) => Object.values(r)[0]!);
const me = { authorization: `Bearer shr_at_${q("SELECT id FROM sessions WHERE role = 'contributor' AND person != 750999 ORDER BY id LIMIT 1")[0]!.slice(4)}` };
const one = { "/api/v1/tasks/:id": q("SELECT DISTINCT task FROM leases ORDER BY task LIMIT 200").map((t) => `/api/v1/tasks/${t}`), "/api/v1/leases/:id": q("SELECT id FROM leases ORDER BY id LIMIT 200").map((t) => `/api/v1/leases/${t}`), "/findings/:id": q("SELECT id FROM intake WHERE state = 'intake' ORDER BY id LIMIT 200").map((t) => `/findings/${t}`) };
const routes = ["/api/v1/snapshot", "/api/v1/tasks", "/api/v1/board", "/api/v1/status/live", "/api/v1/audit/verify", "/api/v1/leases", "/api/v1/leases?include_grace=1", "/api/v1/follow-ups", "/api/v1/designations", "/api/v1/queue", "/api/v1/guardrails", "/api/v1/status", "/api/v1/audit", "/api/v1/questions", "/api/v1/me", "/api/v1/me/attention", "/api/v1/me/ledger"];
const times = new Map<string, number[]>();
let n = 0;
const time = async (name: string, p: string) => {
  const ip = `10.9.${(++n >> 8) & 255}.${n & 255}`, h: Record<string, string> = { "x-forwarded-for": ip, "accept-encoding": "identity", ...(p.includes("/me") ? me : {}) };
  if (p.includes("include_grace")) Object.assign(h, signInternal("0".repeat(64), String(Math.floor(Date.now() / 1000)), `t${n}-${Date.now()}`, "", { method: "GET", pathWithQuery: p }));
  const t = performance.now(), r = await fetch(url + p, { headers: h }), size = (await r.arrayBuffer()).byteLength, ms = performance.now() - t;
  if (r.status !== 200) throw new Error(`${p}: ${r.status}`);
  times.set(name, [...(times.get(name) ?? []), ms]); sizes.set(name, size);
};
const sizes = new Map<string, number>();
for (let k = 0; k < Number(rounds); k++) {
  for (const p of routes) await time(p, p);
  if (k < Number(rounds) - 1) await Bun.sleep(15_500);
}
for (const [name, paths] of Object.entries(one)) for (const p of paths) await time(name, p);
const mid = (a: number[]) => [...a].sort((x, y) => x - y)[Math.floor(a.length / 2)]!;
for (const [name, a] of times) console.log(name.padEnd(34), mid(a).toFixed(1).padStart(9), "ms median", Math.max(...a).toFixed(1).padStart(9), "ms most", String(Math.round(sizes.get(name)! / 1024)).padStart(8), "KB");
