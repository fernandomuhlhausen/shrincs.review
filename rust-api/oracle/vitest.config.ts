// `bunx vitest run -c rust-api/oracle/vitest.config.ts` from the repository root, with ORACLE_OUT set: runs the API's tests and
// records them. See recorder.ts.
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: new URL("../..", import.meta.url).pathname,
  plugins: [{
    name: "oracle-record",
    enforce: "pre",
    transform(code, id) {
      const file = /\/api\/src\/(.+)\.ts$/.exec(id.split("?")[0]!)?.[1];
      if (!file) return;
      if (file === "app") {
        const head = "export function createApp(deps: Deps): App {";
        if (!code.includes(head)) throw new Error("createApp has changed: update rust-api/oracle/vitest.config.ts");
        code = code.replace(head, `export function createApp(deps: Deps): App {
  return (globalThis as any).__oracleRecord(deps, createRecordedApp);
}
function createRecordedApp(deps: Deps): App {`);
      }
      // Every exported `function name(ctx: Ctx, ...)`: a function declaration is a binding that can be reassigned, and importers see it.
      const names = [...code.matchAll(/^export (?:async )?function (\w+)(?:<[^(]*>)?\(\s*ctx: Ctx\b/gm)].map((m) => m[1]);
      return code + names.map((n) => `\n// @ts-ignore\n${n} = (globalThis as any).__oracleWatch?.("${file}.${n}", ${n}) ?? ${n};`).join("");
    },
  }],
  test: {
    include: ["api/test/**/*.test.ts"],
    pool: "forks",
    isolate: true,
    maxWorkers: 6,
    testTimeout: 300_000,
    setupFiles: ["rust-api/oracle/recorder.ts"],
    globalSetup: ["scripts/test/vitest-real-repo-setup.ts"],
  },
});
