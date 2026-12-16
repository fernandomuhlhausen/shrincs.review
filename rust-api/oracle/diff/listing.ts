// Writes src/mcp/listing.json, the lists that the MCP server of TypeScript answers: bun listing.ts WORKTREE WORKTREE OUT.json
const [root, tree] = process.argv.slice(2);
const { makeCtx, defaultConfig } = await import(`${root}/api/src/context.ts`);
const { openDb } = await import(`${root}/api/src/db.ts`);
const { handleMcp } = await import(`${root}/api/src/mcp/server.ts`);
const ctx = makeCtx({ db: openDb(":memory:"), clock: { now: () => new Date() }, repoRoot: tree, config: defaultConfig(), secrets: {}, github: {} } as never);
const call = async (method: string, params: unknown) => {
  const body = { jsonrpc: "2.0", id: 1, method, params };
  const r = await handleMcp(ctx, new Request("https://shrincs.review/api/v1/mcp", { method: "POST", headers: { "content-type": "application/json", accept: "application/json, text/event-stream" }, body: "x" }), body, { person: null, requestId: "r" });
  return (await r.json()).result;
};
const out = { initialize: await call("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "c", version: "1" } }), tools: (await call("tools/list", {})).tools, resources: (await call("resources/list", {})).resources, resourceTemplates: (await call("resources/templates/list", {})).resourceTemplates, prompts: (await call("prompts/list", {})).prompts };
await Bun.write(process.argv[4]!, JSON.stringify(out, null, 1)); process.exit(0);
