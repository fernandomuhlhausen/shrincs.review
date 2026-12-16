// A hash of every record of a checkout, policy and governance. usage: bun load.ts <root> <out>
import { createHash } from "node:crypto";
if (process.versions.bun !== "1.4.5") throw new Error("run this with Bun 1.4.5");
const R = "/srv/shrincs-port/port-a"; const C = await import(R + "/checker/src/index.ts");
const h = (v: unknown) => createHash("sha256").update(JSON.stringify(v)).digest("hex");
const root = process.argv[2]!; const out: string[] = [];
const put = (k: string, f: () => void) => { try { f(); } catch (e: any) { out.push(`${k} error ${e.message.split("\n")[0].replace(/(invalid YAML): .*/, "$1")}`); } };
put("repo", () => { const repo = C.loadRepo(root) as any; const f = repo.findings; delete repo.findings; for (const b of f) out.push(`finding ${b.dir} ${h(b)}`); for (const [k, v] of Object.entries(repo)) if (Array.isArray(v)) { out.push(`${k} ${v.length}`); for (const r of v as any[]) out.push(`${k} ${r.path} ${h(r)}`); } else out.push(`${k} ${h(v)}`); });
put("governance", () => out.push("gov " + h(C.loadGovernance(root)))); put("policy", () => { for (const [k, v] of Object.entries(C.loadPolicy(root))) out.push(`policy ${k} ${h(v)}`); });
await Bun.write(process.argv[3]!, out.join("\n")); process.exit(0);
