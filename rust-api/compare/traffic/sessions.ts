// Gives every generated person in a reads-db.ts database a session with the token shr_at_m_<id>, and keeps clocks current.
//   bun sessions.ts DB
import { createHash } from "node:crypto"; import { DatabaseSync } from "node:sqlite";
const db = new DatabaseSync(process.argv[2]!), now = Date.now(), iso = (t: number) => new Date(t).toISOString();
const cols = (db.prepare("PRAGMA table_info(sessions)").all() as any[]).map((c) => c.name);
const model = db.prepare("SELECT * FROM sessions WHERE role = 'contributor' LIMIT 1").get() as Record<string, unknown>;
const ins = db.prepare(`INSERT OR REPLACE INTO sessions (${cols.join(",")}) VALUES (${cols.map(() => "?").join(",")})`);
const pcols = (db.prepare("PRAGMA table_info(people)").all() as any[]).map((c) => c.name), pm = db.prepare("SELECT * FROM people WHERE tier = 'T2' LIMIT 1").get() as Record<string, unknown>;
const pins = db.prepare(`INSERT OR IGNORE INTO people (${pcols.join(",")}) VALUES (${pcols.map(() => "?").join(",")})`);
db.exec("BEGIN");
for (let i = 0; i < 4000; i++) { const id = 80_000_000 + i; pins.run(...(pcols.map((c) => c === "id" ? id : c === "login" ? `mock-${id}` : c === "tier_checked_at" || c === "updated_at" ? iso(now)
  : c === "tier_inputs" ? JSON.stringify({ account_age_days: 900, contributions: 200, distinct_months: 9, window_days: 365, entry_bar_met: true, accepted_outputs: 0, matched_reviews: 0, match_rate: 0 }) : c === "tier" ? "T1" : pm[c]) as any[])); }
const people = db.prepare("SELECT id FROM people").all() as { id: number }[];
for (const { id } of people) ins.run(...(cols.map((c) => c === "id" ? `ses_m_${id}` : c === "person" ? id : c === "access_hash" ? createHash("sha256").update(`shr_at_m_${id}`).digest("hex")
  : /expires/.test(c) ? iso(now + 30 * 86_400_000) : /hash/.test(c) && model[c] ? createHash("sha256").update(`${c}${id}`).digest("hex") : /_at$|^at$/.test(c) && model[c] ? iso(now) : model[c]) as any[]));
// Leases must be alive on the real clock.
db.prepare("UPDATE leases SET issued_at = ?, last_heartbeat_at = ?, expires_at = ?, hard_deadline = ? WHERE state = 'active'").run(iso(now - 20 * 60_000), iso(now - 10 * 60_000), iso(now + 50 * 60_000), iso(now + 20 * 3_600_000));
db.exec("COMMIT"); db.exec("PRAGMA wal_checkpoint(TRUNCATE)");
console.log("people", people.length, "active leases", (db.prepare("SELECT COUNT(*) n FROM leases WHERE state='active'").get() as any).n);
