// Random calls of the API under Bun, recorded as traces that the replay tool checks:
//   ORACLE_OUT=<dir> CASES=200 bun x --bun vitest run -c rust-api/oracle/diff/vitest.config.ts mission
//   target/release/replay --dir <dir>
// With `bunx vitest` the tests run under Node (process.versions.bun is undefined), as they did for the traces of the whole suite.
import base from "../vitest.config.ts";

/** The recorder replaces `crypto.randomBytes` and `randomUUID`. Under Bun a named import does not see that, so go through the default export. */
const random = {
  name: "seeded-random",
  enforce: "pre" as const,
  transform(code: string, id: string) {
    if (!/\/(api|checker)\/(src|test)\//.test(id)) return;
    return code.replace(/import \{([^}]*)\} from "node:crypto";/, (line, names: string) => {
      const all = names.split(",").map((n) => n.trim()).filter(Boolean);
      const drawn = all.filter((n) => n === "randomBytes" || n === "randomUUID");
      if (!drawn.length) return line;
      return `import { ${all.filter((n) => !drawn.includes(n)).join(", ")} } from "node:crypto"; import nodeCrypto from "node:crypto"; ${drawn.map((n) => `const ${n}: typeof nodeCrypto.${n} = ((...a: any[]) => (nodeCrypto as any).${n}(...a)) as any;`).join(" ")}`;
    });
  },
};

export default { ...base, plugins: [random, ...base.plugins], test: { ...base.test, include: ["rust-api/oracle/diff/*.fuzz.ts"], maxWorkers: 2 } };
