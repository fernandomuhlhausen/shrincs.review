// Audit chains with halves of characters (cut emoji) in every field, written by one side and verified by both.
//
//   bun audit.ts WORKTREE DIR write      # entries.json, and ts.db with the chain TypeScript makes of them
//   audit DIR                            # the Rust side, audit.rs: verifies ts.db, writes rust.db
//   bun audit.ts WORKTREE DIR verify     # verifies rust.db, and compares the rows
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { source } from "./random.ts";

const [root, dir, mode] = process.argv.slice(2) as [string, string, string];
const { appendAudit, verifyDbChain } = await import(`${root}/api/src/audit.ts`);
const { openDb } = await import(`${root}/api/src/db.ts`);
const rows = (db: any) => JSON.stringify(db.prepare("SELECT *, hex(reason) AS h FROM audit ORDER BY seq").all());
if (mode === "write") {
  mkdirSync(dir, { recursive: true });
  const { pick, chance, list, int } = source(11);
  const text = () => pick(["a plain reason", "é😀 cut", "two words", `${"word ".repeat(20)}`, "x y"]).slice(0, 1 + int(300));
  // In half of the files the columns hold whole characters only: a cut one is stored as U+FFFD, and then the hash of its entry does not verify.
  for (const n of [0, 1]) {
    const own = () => (n ? text() : text().toWellFormed());
    const entries = Array.from({ length: 400 }, (_, i) => ({
      at: "2026-12-15T22:00:00.000Z", actor: own(), op: "a.b", object: own(), prior_state: chance(0.5) ? own() : null, new_state: chance(0.5) ? own() : null, reason: chance(0.7) ? own() : null, request_id: `r${i}`,
      data: chance(0.8) ? { [text()]: text(), list: list(4, text), nested: { [text()]: { [text()]: [text(), null, 1.5] } } } : null,
    }));
    writeFileSync(`${dir}/entries${n}.json`, JSON.stringify(entries));
    rmSync(`${dir}/ts${n}.db`, { force: true });
    const db = openDb(`${dir}/ts${n}.db`);
    for (const e of entries) appendAudit(db, { ...e, data: e.data ?? undefined });
    console.log(`ts${n}.db:`, JSON.stringify(verifyDbChain(db)));
    db.close();
  }
} else {
  for (const n of [0, 1]) {
    const [ts, rust] = [openDb(`${dir}/ts${n}.db`), openDb(`${dir}/rust${n}.db`)];
    console.log(`rust${n}.db:`, JSON.stringify(verifyDbChain(rust)), "rows equal:", rows(ts) === rows(rust), (ts.prepare("SELECT COUNT(*) n FROM audit WHERE data LIKE '%\\ud%'").get() as any).n, "entries with halves");
    ts.close(); rust.close();
  }
}
process.exit(0);
