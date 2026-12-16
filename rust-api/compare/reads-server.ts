// The TypeScript API under Bun on a copy of the database of reads-db.ts, on the clock of FIXED_NOW, or the real one.
//   PORT=.. DB_PATH=.. CONTENT_ROOT=.. SPOOL=.. [FIXED_NOW=..] [READ_WORKERS=0] bun rust-api/compare/reads-server.ts
import { readFileSync } from "node:fs";
import { LeanRecordCache, loadPolicy, loadRepo, parseKeyring } from "../../checker/src/index.ts";
import { createApp } from "../../api/src/app.ts";
import { defaultConfig } from "../../api/src/context.ts";
import { openDb } from "../../api/src/db.ts";

const root = process.env.CONTENT_ROOT!, fixed = process.env.FIXED_NOW, recordCache = new LeanRecordCache(process.env.SPOOL!);
const project = JSON.parse(readFileSync(`${root}/config/project.json`, "utf8"));
const config = defaultConfig({ siteOrigin: project.siteOrigin, apiBase: project.apiBase, protocolVersion: project.protocolVersion, contentRepo: project.contentRepo, minisignPubkey: project.minisignPubkey ?? null, minisignKeys: parseKeyring(readFileSync(`${root}/protocol/signing-keys.json`, "utf8")) });
const { app } = createApp({
  recordCache, repo: loadRepo(root, undefined, recordCache), skipStartupImport: true, db: openDb(process.env.DB_PATH!), clock: { now: () => (fixed ? new Date(fixed) : new Date()) }, github: {} as never, repoRoot: root, policy: loadPolicy(root), config,
  secrets: { internalHmacKey: "0".repeat(64), addressHashKey: "0".repeat(32), botRequestKey: "0".repeat(32) }, ...(process.env.READ_WORKERS === "0" ? {} : { readWorkers: { spoolDir: process.env.SPOOL! } }),
} as never);
await app.ready();
const s = Bun.serve({ port: Number(process.env.PORT), hostname: "127.0.0.1", fetch: (r) => app.fetch(r), idleTimeout: 200 });
console.log("listening on", s.port, "bun", process.versions.bun);
