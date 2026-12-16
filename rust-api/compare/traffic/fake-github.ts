// The four GitHub endpoints content sync reads, served from tarballs on this machine.
//   bun fake-github.ts PORT TARS   (TARS holds <40-digit sha>.tar.gz)   POST /head?sha=... moves main.
const [port, tars] = [Number(process.argv[2]), process.argv[3]!];
let head = process.env.HEAD_SHA!;
const commit = (sha: string) => ({ sha, commit: { committer: { date: sha < "5" ? "2026-12-15T20:00:00Z" : "2026-12-15T23:00:00Z" } } });
Bun.serve({ port, hostname: "127.0.0.1", idleTimeout: 200, fetch: async (r) => {
  const u = new URL(r.url);
  if (r.method === "POST" && u.pathname === "/head") { head = u.searchParams.get("sha")!; return new Response("ok\n"); }
  const m = /^\/repos\/[^/]+\/[^/]+\/(commits|compare|tarball)\/(.+)$/.exec(u.pathname);
  console.log(r.method, u.pathname);
  if (!m) return new Response("{}", { status: 404 });
  if (m[1] === "compare") { const [a, b] = m[2]!.split("..."); return Response.json({ status: a === b ? "identical" : a! < b! ? "ahead" : "behind" }); }
  if (m[1] === "tarball") return new Response(Bun.file(`${tars}/${m[2]}.tar.gz`));
  const sha = m[2] === "main" ? head : m[2]!, etag = `"${sha}"`;
  if (m[2] === "main" && r.headers.get("if-none-match") === etag) return new Response(null, { status: 304 });
  return Response.json(commit(sha), { headers: { etag } });
} });
console.log("fake github on", port);
