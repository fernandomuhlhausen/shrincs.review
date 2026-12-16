// Grows a reads-db.ts database to the size of production on 2026-12-16: 46,500 tasks, 62,700 leases, 178,000 ledger and 770,000
// audit rows. The added tasks are answered questions with ended leases and merged pull requests. Run sessions.ts after it.
//   bun grow.ts DB
import { createHash } from "node:crypto"; import { DatabaseSync } from "node:sqlite";
import { canonical } from "../../../api/src/util.ts";
const db = new DatabaseSync(process.argv[2]!), DAY = 86_400_000, now = Date.now(), iso = (t: number) => new Date(t).toISOString();
let seed = 11; const rnd = (n: number) => (seed = (seed * 48271) % 2147483647) % n, one = <T>(a: T[]) => a[rnd(a.length)]!;
const row = (sql: string) => db.prepare(sql).get() as any, n = (t: string) => row(`SELECT COUNT(*) AS n FROM ${t}`).n as number;
const into = (t: string) => { const c = (db.prepare(`PRAGMA table_info(${t})`).all() as any[]).map((x) => x.name), s = db.prepare(`INSERT INTO ${t} (${c.join(",")}) VALUES (${c.map(() => "?").join(",")})`); return (r: Record<string, unknown>) => void s.run(...(c.map((k) => r[k] ?? null) as any[])); };
const people = (db.prepare("SELECT id FROM people").all() as any[]).map((p) => p.id as number), models = ["claude-opus-5-5", "openai/gpt-6.1", "gemini-3", "qwen3"];
db.exec("PRAGMA synchronous = OFF; BEGIN");
const task = into("tasks"), model = row("SELECT * FROM tasks WHERE synthetic = 1 AND base_state = 'done' AND kind = 'lead-research' LIMIT 1"), added: string[] = [];
const top = row("SELECT MAX(CAST(substr(id, 6) AS INTEGER)) AS n FROM tasks").n as number;
for (let i = n("tasks"), k = 1; i < 46_500; i++, k++) {
  const id = `TASK-${top + k}`; added.push(id);
  task({ ...model, id, title: `Follow-up: LEAD-auto-GRV-8${String(k).padStart(5, "0")}-1`, subject: `LEAD-auto-GRV-8${String(k).padStart(5, "0")}-1`, parent_task: null });
}
db.prepare("INSERT INTO counters (prefix, next) VALUES ('TASKGEN', ?) ON CONFLICT(prefix) DO UPDATE SET next = MAX(next, excluded.next)").run(top + added.length + 1);
const lease = into("leases"), pull = into("prs"), submission = into("submissions"), reserved = into("lease_ids"), note = db.prepare("INSERT INTO notes (lease, task, author, type, content, at) VALUES (?, ?, ?, 'progress', ?, ?)");
const answers = new Map<string, string[]>(), done = (db.prepare("SELECT id FROM tasks WHERE kind = 'lead-research' AND base_state = 'done' ORDER BY id").all() as any[]).map((t) => t.id as string);
const ids: string[] = []; let pr = 200_000;
for (let i = n("leases"), k = 0; i < 62_700; i++, k++) {
  const id = `LSE-8${String(k).padStart(6, "0")}`, t = k < added.length ? added[k]! : one(done), holder = one(people), state = k < added.length ? "fulfilled" : one(["fulfilled", "released", "released", "expired"]), at = now - DAY / 2 - rnd(12 * DAY), end = iso(at + rnd(DAY / 2));
  ids.push(id);
  lease({ id, task: t, slot: 1 + (k % 3), holder, kind: "lead-research", agent: JSON.stringify({ tool: "cc", model: one(models), autonomy: "supervised", operator_reviewed: true, protocol_version: "0.3.9" }), issued_at: iso(at), last_heartbeat_at: end, expires_at: end, hard_deadline: iso(at + DAY / 2),
    extensions_used: 0, points_locked: 25, state, release_reason: state === "released" ? one(["submitted", "submitted", "other"]) : null, ended_at: end, hb_seq: 0, ext_seq: 0, last_checkpoint_at: iso(at), exclusive: 1, picked: 0 });
  reserved({ id: `FND-8${String(k).padStart(6, "0")}`, lease: id, prefix: "FND", person: holder, at: iso(at), preallocated: 1 });
  if (k % 2) note.run(id, t, holder, "Read the state machine; no flaw so far.", end);
  if (state !== "fulfilled") continue;
  pull({ pr: ++pr, author: holder, state: "merged", lease: id, updated_at: end });
  submission({ lease: id, pr, pr_url: `https://github.com/shrincsnet/shrincs.review/pull/${pr}`, claim_hash: "h", receipt_time: end, closing: 1, at: end });
  answers.set(t, [...(answers.get(t) ?? []), id]);
}
const ledger = into("ledger");
for (let seq = row("SELECT MAX(seq) AS n FROM ledger").n + 1, i = n("ledger"); i < 178_000; i++, seq++) ledger({ seq, person: one(people), centipoints: rnd(900), event: "review", subject: `REV-G${seq}`, policy_version: "points-1", at: iso(now - 6 * DAY + i), agent: JSON.stringify({ model: one(models) }) });
let { seq, hash: prev_hash } = row("SELECT seq, hash FROM audit ORDER BY seq DESC LIMIT 1"); const audit = into("audit");
const entry = (op: string, object: string, actor: string, at: string, data: object, new_state: string) => {
  const e = { seq: ++seq, at, actor, op, object, prior_state: null, new_state, reason: null, request_id: `req_${seq}`, data, prev_hash };
  prev_hash = createHash("sha256").update(canonical(e as never)).digest("hex"); audit({ ...e, data: JSON.stringify(data), hash: prev_hash });
};
const known = new Set((db.prepare("SELECT object FROM audit WHERE op = 'task.answered'").all() as any[]).map((r) => r.object));
for (const [t, leases] of answers) if (!known.has(t)) entry("task.answered", t, "system:import", iso(now - DAY), { answers: [], leases }, "answered");
for (let i = n("audit"); i < 770_000; i++) { const at = iso(now - 5 * DAY + i * 500); entry(one(["lease.heartbeat", "lease.heartbeat", "lease.heartbeat", "lease.issue", "note.post", "ledger.post"]), one(ids), `u${one(people)}`, at, { expires_at: at, hb_seq: rnd(9) }, "active"); }
db.exec("COMMIT; PRAGMA wal_checkpoint(TRUNCATE); ANALYZE;");
console.log(Object.fromEntries(["tasks", "leases", "ledger", "audit", "prs", "submissions", "notes", "people"].map((t) => [t, n(t)])));
