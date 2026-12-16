// Mock agents against one server, at a fixed rate that does not wait for the server, so that a stall shows as latency.
//   bun drive.ts PORT DB SCALE SECONDS SYNC_AT FAKE_GITHUB_PORT SHA PID OUT
// SCALE 1 is the busiest minute seen in production for reads (2026-12-16 01:01 UTC) plus an assumed share of writes.
import { randomUUID } from "node:crypto"; import { readFileSync, writeFileSync } from "node:fs"; import { DatabaseSync } from "node:sqlite";
import { signInternal } from "../../../checker/src/internal-hmac.ts";
const [port, dbPath, scaleS, secsS, syncS, gh, sha, pid, out] = process.argv.slice(2) as string[];
const scale = Number(scaleS), secs = Number(secsS), syncAt = Number(syncS), key = "0".repeat(64), base = `http://127.0.0.1:${port}`;
const db = new DatabaseSync(dbPath!, { readOnly: true });
const held = db.prepare("SELECT id, holder FROM leases WHERE state = 'active' ORDER BY id").all() as { id: string; holder: number }[];
const tasks = (db.prepare("SELECT id FROM tasks WHERE base_state = 'open' ORDER BY id LIMIT 5000").all() as { id: string }[]).map((t) => t.id);
db.close();
let seed = 7, ip = 0, pr = 500_000, person = 0, beat = 0; const rnd = (n: number) => (seed = (seed * 48271) % 2147483647) % n;
const words = ["counter", "merkle", "signature", "hash", "depth", "forgery", "grinding", "restore", "budget", "descriptor", "tweak", "leaf", "chain", "digest"];
const AGENT = { tool: "mock-agent", model: "acme/model-1", autonomy: "supervised", operator_reviewed: true, protocol_version: "0.3.4" };
const addr = () => { ip++; return `10.${(ip >> 16) & 255}.${(ip >> 8) & 255}.${ip & 255}`; };
const open: unknown[] = [];
type Hit = { name: string; due: number; ms: number; status: number; code?: string }; const hits: Hit[] = []; const t0 = performance.now() + 500;
async function hit(name: string, due: number, method: string, path: string, headers: Record<string, string>, body?: string): Promise<any> {
  let status = 0, json: any, code: string | undefined;
  try {
    const r = await fetch(base + path, { method, headers: { "x-forwarded-for": addr(), ...headers }, body, signal: AbortSignal.timeout(60_000) });
    status = r.status; const text = await r.text();
    if (text.length < 200_000) { try { json = JSON.parse(text); } catch { /* not JSON */ } }
    if (status !== 200) code = text.replace(/"retry_after":\d+/, "").slice(0, 90);
    else if (path === "/api/v1/mcp" && (json?.error || json?.result?.isError)) { status = 598; code = text.slice(0, 80); }
  } catch (e) { code = (e as Error).name; }
  hits.push({ name, due, ms: performance.now() - t0 - due, status, code }); return status === 200 ? json : undefined;
}
const user = (id: number) => ({ authorization: `Bearer shr_at_m_${id}`, "content-type": "application/json", "idempotency-key": randomUUID() });
const signed = (method: string, p: string, body = "") => ({ "content-type": "application/json", ...signInternal(key, String(Math.floor(Date.now() / 1000)), randomUUID(), body, { method, pathWithQuery: p }) });
const now = () => performance.now() - t0;
const event = (due: number, ev: object) => { const b = JSON.stringify(ev); return hit("W event", due, "POST", "/internal/events", signed("POST", "/internal/events", b), b); };
const mix: [number, (due: number) => unknown][] = [
  [286, (d) => hit("R designations", d, "GET", "/internal/designations", signed("GET", "/internal/designations"))],
  [185, (d) => { const l = held[rnd(held.length)]!, p = `/internal/leases/verify?lease=${l.id}&holder=${l.holder}`; return hit("R lease verify", d, "GET", p, signed("GET", p)); }],
  [17, (d) => hit("R task", d, "GET", `/api/v1/tasks/${tasks[rnd(tasks.length)]}`, {})],
  [30, (d) => hit("R task list", d, "GET", "/api/v1/tasks", {})],
  [4, (d) => hit("R audit", d, "GET", "/api/v1/audit", {})],
  [47, (d) => hit("R mcp search", d, "POST", "/api/v1/mcp", { accept: "application/json, text/event-stream", "content-type": "application/json", "mcp-protocol-version": "2025-06-18" },
    JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "search", arguments: { query: `${words[rnd(words.length)]} ${words[rnd(words.length)]}` } } }))],
  [60, (d) => hit("R status", d, "GET", "/api/v1/status", {})],
  [30, (d) => hit("R me", d, "GET", "/api/v1/me", { authorization: `Bearer shr_at_m_${80_000_000 + rnd(4000)}` })],
  [120, (d) => { const l = held[beat++ % held.length]!; return hit("W heartbeat", d, "POST", `/api/v1/leases/${l.id}/heartbeat`, user(l.holder), "{}"); }],
  // One agent's work: a task, a note, a pull request, its check, and the release. Each request is due when the one before is answered.
  [40, async (d) => {
    const id = 80_000_000 + (person++ % 4000), got = await hit("W next task", d, "POST", "/api/v1/leases/next", user(id), JSON.stringify({ agent: AGENT })), lease = got?.lease?.id as string | undefined;
    if (!lease) return;
    await hit("W note", now(), "POST", `/api/v1/leases/${lease}/notes`, user(id), JSON.stringify({ type: "progress", content: "Read the state machine; no flaw so far. Next: the restore path." }));
    const n = ++pr; await event(now(), { type: "pr.opened", pr: n, author: id, lease });
    const p = `/internal/leases/verify?lease=${lease}&holder=${id}`; await hit("R lease verify", now(), "GET", p, signed("GET", p));
    await hit("W release", now(), "POST", `/api/v1/leases/${lease}/release`, user(id), JSON.stringify({ reason: "submitted" }));
    if (n % 2) await event(now(), { type: "pr.merged", pr: n });
  }],
];
// FLOOD=<n>: n requests a second beside the mix that have no right to anything: events without a key, heartbeats with a made-up token.
const flood = Number(process.env.FLOOD ?? 0), noise = flood && setInterval(() => {
  for (let i = 0; i < flood / 20; i++) {
    const d = now(); if (d < 0 || d > secs * 1000) return;
    if (i % 2) open.push(hit("X flood event", d, "POST", "/internal/events", { "content-type": "application/json" }, '{"type":"pr.merged","pr":1}'));
    else open.push(hit("X flood beat", d, "POST", `/api/v1/leases/${held[rnd(held.length)]!.id}/heartbeat`, { authorization: `Bearer shr_at_none_${i}`, "idempotency-key": randomUUID(), "content-type": "application/json" }, "{}"));
  }
}, 50);
const total = mix.reduce((a, m) => a + m[0], 0), per = (total * scale) / 60;
const mem: { at: number; rss: number; cpu: number }[] = [];
const sample = () => { const s = readFileSync(`/proc/${pid}/stat`, "utf8").split(") ")[1]!.split(" "); mem.push({ at: now(), rss: Number(s[21]) * 4096, cpu: (Number(s[11]) + Number(s[12])) / 100 }); };
const timer = setInterval(sample, 250); let synced = false;
for (let i = 0; i / per < secs; i++) {
  const due = (i / per) * 1000, wait = due - now(); if (wait > 1) await Bun.sleep(wait);
  if (!synced && syncAt > 0 && due >= syncAt * 1000) { synced = true; await fetch(`http://127.0.0.1:${gh}/head?sha=${sha}`, { method: "POST" }); }
  let k = rnd(total), m = 0; while (k >= mix[m]![0]) k -= mix[m++]![0]; open.push(mix[m]![1](due));
}
if (noise) clearInterval(noise);
await Promise.all(open); clearInterval(timer); sample();
const q = (v: number[], p: number) => v[Math.min(v.length - 1, Math.floor(v.length * p))]!, f = (n: number) => n.toFixed(n < 10 ? 2 : 0).padStart(8);
console.log(`scale ${scale}: ${per.toFixed(1)} starts/s for ${secs} s${syncAt > 0 ? `, new content at ${syncAt} s` : ""}`);
// Percentiles of the successful answers only: a fast refusal must not look like a fast answer. What failed stands beside them.
console.log("                         ok   p50 ms   p95 ms   p99 ms   max ms   failed");
for (const n of [...new Set(hits.map((h) => h.name))].sort().concat("ALL")) {
  const h = hits.filter((x) => n === "ALL" || x.name === n), good = h.filter((x) => x.status === 200), v = good.map((x) => x.ms).sort((a, b) => a - b), bad: Record<string, number> = {};
  for (const x of h) if (x.status !== 200) bad[`${x.status || "no answer"} ${x.code}`] = (bad[`${x.status || "no answer"} ${x.code}`] ?? 0) + 1;
  const ms = v.length ? [q(v, 0.5), q(v, 0.95), q(v, 0.99), v[v.length - 1]!].map(f).join(" ") : "       -        -        -        -";
  console.log(`${n.padEnd(17)} ${String(good.length).padStart(9)} ${ms} ${String(h.length - good.length).padStart(8)}  ${n === "ALL" ? "" : Object.entries(bad).map(([a, b]) => `${a}: ${b}`).join(", ")}`);
}
const a = mem[0]!, z = mem[mem.length - 1]!; console.log(`cpu ${((z.cpu - a.cpu) / ((z.at - a.at) / 1000) * 100).toFixed(0)}% of one core, memory start ${(a.rss / 2 ** 30).toFixed(2)} GB, peak ${(Math.max(...mem.map((m) => m.rss)) / 2 ** 30).toFixed(2)} GB, end ${(z.rss / 2 ** 30).toFixed(2)} GB`);
writeFileSync(out!, JSON.stringify({ hits, mem }));
process.exit(0);
