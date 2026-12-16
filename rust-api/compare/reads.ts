// Compares every read route of two servers on the database of reads-db.ts, as each kind of caller: status, every header and body.
//   bun rust-api/compare/reads.ts TS_URL RUST_URL DB_PATH     (DB_PATH is only read, to choose IDs)
import { randomUUID } from "node:crypto";
import { DatabaseSync } from "node:sqlite";
import { signInternal } from "../../checker/src/internal-hmac.ts";

/* eslint-disable @typescript-eslint/no-explicit-any */
const [A, B, path] = process.argv.slice(2) as [string, string, string];
const now = Date.parse(process.env.FIXED_NOW ?? "2026-12-15T22:00:00.000Z"), db = new DatabaseSync(path, { readOnly: true });
const q = (s: string) => (db.prepare(s).all() as any[]).map((r) => Object.values(r)[0] as string);
let ip = 0;
const people = q("SELECT id FROM sessions ORDER BY id"), holder = q("SELECT holder FROM leases WHERE state = 'active' LIMIT 1");
const token = (id: string) => `shr_at_${id.replace(/^ses_/, "")}`;
const callers: [string, Record<string, string>][] = [["anonymous", {}], ...people.map((id): [string, Record<string, string>] => [id, { authorization: `Bearer ${token(id)}` }]), ["cookie", { cookie: `__Host-shrincs_session=${token(people[0]!)}` }]];
const signed = (p: string) => signInternal("0".repeat(64), String(now / 1000), randomUUID(), "", { method: "GET", pathWithQuery: p }) as unknown as Record<string, string>;
// Each server draws its own boundaries and request IDs, and has its own memory.
const plain = (s: string) => s.replace(/(?<![0-9a-f])[0-9a-f]{32}(?![0-9a-f])/g, "BOUNDARY").replace(/"memory":\{[^}]*\}/, '"memory":0');
const get = async (base: string, p: string, h: Record<string, string>, n: number, method = "GET") => {
  const r = await fetch(base + p, { method, headers: { "x-forwarded-for": `10.${(n >> 16) & 255}.${(n >> 8) & 255}.${n & 255}`, "accept-encoding": "identity", ...h } });
  // `date` is the runtime's, and Node's and hyper's framing of a body is not the API's.
  // Bun sends a large body, which the API hands it as a stream, without the Content-Length the API set. The live status holds memory sizes.
  const body = await r.text(), sized = Math.max(body.length, Number(r.headers.get("content-length") ?? 0)) < 1 << 20 && !p.endsWith("/live");
  const headers = [...r.headers].filter(([k]) => !["date", "x-request-id", "connection", "keep-alive", "transfer-encoding"].includes(k) && (sized || k !== "content-length"));
  return { status: r.status, headers: headers.map((x) => x.join(": ")).sort().join("\n"), body: plain(body) };
};
const tally = new Map<string, [number, number]>(), bodies = new Map<string, string>();
async function compare(route: string, p: string, caller: string, h: Record<string, string>, method?: string) {
  const n = ++ip, [a, b] = await Promise.all([get(A, p, h, n, method), get(B, p, h, n, method)]);
  const t = tally.get(route) ?? [0, 0]; tally.set(route, t); t[0]++;
  if (a.status === b.status && a.headers === b.headers && a.body === b.body) return a;
  t[1]++;
  if (t[1] <= 2) {
    let i = 0; while (i < a.body.length && a.body[i] === b.body[i]) i++;
    console.log(`DIFF ${p} as ${caller}: ${a.status} ${b.status}`, a.headers === b.headers ? "" : `\n  ts   ${a.headers.replace(/\n/g, " | ")}\n  rust ${b.headers.replace(/\n/g, " | ")}`, a.body === b.body ? "" : `\n  ts   ${a.body.slice(Math.max(0, i - 80), i + 160)}\n  rust ${b.body.slice(Math.max(0, i - 80), i + 160)}`);
  }
  return a;
}
const every = (n: number) => `WHERE rowid % ${n} = 0`;
const whole = ["/api/v1/tasks?limit=50", "/api/v1/tasks?limit=500&cursor=c4000&state=open", "/api/v1/tasks?cursor=c999999", "/api/v1/tasks?limit=501", "/api/v1/follow-ups?limit=20&offset=300", "/api/v1/follow-ups?offset=x", "/api/v1/follow-ups?target=IMP-net-node&limit=50", "/api/v1/follow-ups?target=GRV-000100", "/api/v1/questions?target=IMP-net-node", "/api/v1/questions?target=%20", "/api/v1/tasks", "/api/v1/tasks?claimable=1", "/api/v1/tasks?kind=lead-research&state=open", "/api/v1/tasks?state=backlog", "/api/v1/queue", "/api/v1/status", "/api/v1/status/live", "/api/v1/designations", "/api/v1/board", "/api/v1/leases", "/api/v1/audit", "/api/v1/audit/verify", "/api/v1/snapshot",
  "/api/v1/guardrails", "/api/v1/follow-ups", "/api/v1/implementer", "/api/v1/questions", "/api/v1/questions/queue", "/api/v1/implementer/focus", "/api/v1/implementer/context-index", "/api/v1/implementer/watch", "/api/v1/implementer/watch?format=rss&scope=bip", "/api/v1/misalignments", "/api/v1/me", "/api/v1/me/attention", "/api/v1/me/ledger", "/api/v1/auth/sessions", "/auth/sessions"];
for (const p of whole) for (const [who, h] of callers) {
  const a = await compare(p.split("?")[0]!, p, who, h);
  // Public means the same for everyone.
  if (!/\/me|sessions/.test(p) && a) { if (bodies.has(p) && bodies.get(p) !== a.body) console.log(`NOT PUBLIC ${p} differs as ${who}`); bodies.set(p, a.body); }
}
for (const p of whole) await compare(`HEAD ${p.split("?")[0]}`, p, "anonymous", {}, "HEAD");
// Compressed, as browsers and the CDN ask for it. The compressors differ, so the length may too.
await compare("/api/v1/snapshot, gzip", "/api/v1/snapshot", "anonymous", { "accept-encoding": "gzip, br" });
const detail: [string, string[]][] = [
  ["/api/v1/tasks/:id", [...q(`SELECT id FROM tasks ${every(17)}`), ...q("SELECT DISTINCT task FROM leases ORDER BY task LIMIT 1500"), "TASK-999999999", "x", "%20"].map((id) => `/api/v1/tasks/${id}`)], ["/api/v1/leases/:id", [...q(`SELECT id FROM leases ${every(7)}`), "x"].map((id) => `/api/v1/leases/${id}`)],
  ["/findings/:id", q(`SELECT id FROM intake ${every(1)}`).flatMap((id, i) => [`/findings/${id}${["", "/", "/index.html"][i % 3]}`])], ["/api/v1/designations/:id", [...q(`SELECT object FROM designations ${every(9)}`), "x"].map((id) => `/api/v1/designations/${id}`)],
  ["/api/v1/protocol/:version", ["latest", "0.1.0", ...Array.from({ length: 12 }, (_, i) => `0.3.${i}`), "0.2.0", "1.0.0", "..", "a%2fb"].map((v) => `/api/v1/protocol/${v}`)], ["/api/v1/implementer/subjects/:id", q(`SELECT object FROM designations ${every(40)}`).map((id) => `/api/v1/implementer/subjects/${id}`)],
  ["/api/v1/audit", ["?after=100", "?after=100&limit=7", "?limit=99999", "?limit=0", "?after=-4&limit=abc", "?after=1e9", "?limit=", "?after=2.7&limit=3.9", ...q("SELECT DISTINCT op FROM audit").map((o) => `?op=${o}&limit=40`), ...q("SELECT DISTINCT object FROM audit ORDER BY object LIMIT 40").map((o) => `?object=${encodeURIComponent(o)}`)].map((s) => `/api/v1/audit${s}`)],
];
for (const [route, paths] of detail) for (const [i, p] of paths.entries()) await compare(route, p, callers[i % callers.length]![0], callers[i % callers.length]![1]);
const grace = "/api/v1/leases?include_grace=1";
for (const h of [signed(grace), { ...signed(grace), "x-shrincs-delivery": "a.b" }, { ...signed(grace), "x-shrincs-timestamp": "1" }, {}, callers[1]![1]]) await compare("leases, signed", grace, "signed", h as Record<string, string>);
for (const p of ["/internal/people", "/internal/designations", "/internal/orchestrator/research"]) await compare(p, p, "signed", signed(p));
console.log("\nroute".padEnd(52), "compared  different");
for (const [k, [n, d]] of tally) console.log(k.padEnd(52), String(n).padStart(8), String(d).padStart(10));
console.log("holders with active leases:", holder.length, "callers:", callers.map((c) => c[0]).join(", "));
process.exit([...tally.values()].some((t) => t[1]) ? 1 : 0);
