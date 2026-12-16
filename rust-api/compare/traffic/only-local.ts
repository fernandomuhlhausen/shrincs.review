// Preloaded into the TypeScript server: GitHub is the fake one, and every other host is refused.
const real = globalThis.fetch, fake = `http://127.0.0.1:${process.env.FAKE_GITHUB}`;
globalThis.fetch = Object.assign((input: RequestInfo | URL, init?: RequestInit) => {
  const url = new URL(input instanceof Request ? input.url : String(input));
  if (url.hostname === "api.github.com") return real(`${fake}${url.pathname}${url.search}`, init ?? (input instanceof Request ? input : undefined));
  if (url.hostname === "127.0.0.1") return real(input as RequestInfo, init);
  return Promise.reject(new Error(`blocked: ${url.hostname}`));
}, real) as typeof fetch;
