import { expect, it } from "vitest";
import { FOLLOW_UPS_PAGE_DEFAULT, FOLLOW_UPS_PAGE_MAX } from "../src/http-community.ts";
import { makeEnv } from "./helpers.ts";

interface FollowUpsBody {
  generated_at: string;
  follow_ups: { id: string; title: { boundary: string; content: string } }[];
  priority_proposals: unknown[];
}

function addFollowUps(env: ReturnType<typeof makeEnv>, count: number) {
  const data = env.ctx.repo!.findings[0]!.finding.data;
  data.follow_ups = Array.from({ length: count }, (_, i) => ({
    title: `Follow-up title ${i + 1}`,
    question: `Follow-up question ${i + 1}?`,
    why: `Follow-up reason ${i + 1}.`,
    targets: ["SPC-state"],
  }));
}

async function getFollowUps(env: ReturnType<typeof makeEnv>, path = "/api/v1/follow-ups") {
  const res = await env.req("GET", path);
  expect(res.status, path).toBe(200);
  return (await res.json()) as FollowUpsBody;
}

const normalize = (value: unknown) => JSON.parse(JSON.stringify(value).replace(/[0-9a-f]{32}/g, "BOUNDARY"));

it("keeps the full follow-up response unchanged when pagination is absent or empty", async () => {
  const env = makeEnv();
  addFollowUps(env, 3);
  const full = await getFollowUps(env);
  expect(Object.keys(full)).toEqual(["generated_at", "follow_ups", "priority_proposals"]);
  expect(full.follow_ups).toHaveLength(3);

  expect(normalize(await getFollowUps(env, "/api/v1/follow-ups?limit=&offset="))).toEqual(normalize(full));
  expect(normalize(await getFollowUps(env, "/api/v1/follow-ups?q=ignored"))).toEqual(normalize(full));
});

it("pages opt-in follow-ups without adding response fields and reconstructs the full list", async () => {
  const env = makeEnv();
  addFollowUps(env, 7);
  const full = await getFollowUps(env);
  expect(full.follow_ups).toHaveLength(7);

  const seen: FollowUpsBody["follow_ups"] = [];
  for (const [offset, expectedLength] of [[0, 3], [3, 3], [6, 1], [7, 0]] as const) {
    const page = await getFollowUps(env, `/api/v1/follow-ups?limit=3&offset=${offset}`);
    expect(Object.keys(page)).toEqual(["generated_at", "follow_ups", "priority_proposals"]);
    expect(page.generated_at).toBe(full.generated_at);
    expect(page.priority_proposals).toEqual(full.priority_proposals);
    expect(page.follow_ups).toHaveLength(expectedLength);
    seen.push(...page.follow_ups);
  }
  expect(normalize(seen)).toEqual(normalize(full.follow_ups));

  // Repeated parameters use the first value, matching the public cache key.
  const firstWins = await getFollowUps(env, "/api/v1/follow-ups?limit=2&limit=5&offset=1&offset=4");
  expect(normalize(firstWins.follow_ups)).toEqual(normalize(full.follow_ups.slice(1, 3)));
});

it("bounds offset-only pages to the default page size and accepts the maximum limit", async () => {
  const env = makeEnv();
  addFollowUps(env, 105);
  const full = await getFollowUps(env);
  expect(full.follow_ups.length).toBeGreaterThan(FOLLOW_UPS_PAGE_DEFAULT);

  const first = await getFollowUps(env, "/api/v1/follow-ups?offset=0");
  expect(first.follow_ups).toHaveLength(FOLLOW_UPS_PAGE_DEFAULT);
  expect(normalize(first.follow_ups)).toEqual(normalize(full.follow_ups.slice(0, FOLLOW_UPS_PAGE_DEFAULT)));

  const rest = await getFollowUps(env, `/api/v1/follow-ups?offset=${FOLLOW_UPS_PAGE_DEFAULT}`);
  expect(normalize(rest.follow_ups)).toEqual(normalize(full.follow_ups.slice(FOLLOW_UPS_PAGE_DEFAULT)));

  const capped = await getFollowUps(env, `/api/v1/follow-ups?limit=${FOLLOW_UPS_PAGE_MAX}`);
  expect(capped.follow_ups).toHaveLength(full.follow_ups.length);
  expect(normalize(capped.follow_ups)).toEqual(normalize(full.follow_ups));
});

it("rejects invalid limit and offset values with a declared 400", async () => {
  const env = makeEnv();
  addFollowUps(env, 2);
  for (const query of ["limit=0", "limit=-1", `limit=${FOLLOW_UPS_PAGE_MAX + 1}`, "limit=1.5", "limit=abc", "limit=1e2", "limit=+1", "limit=%201"]) {
    const res = await env.req("GET", `/api/v1/follow-ups?${query}`);
    expect(res.status, query).toBe(400);
    expect(await res.json(), query).toEqual({
      error: "invalid-input", reason: `limit: integer 1..${FOLLOW_UPS_PAGE_MAX}`,
    });
  }
  for (const query of ["offset=-1", "offset=1.5", "offset=abc", "offset=1e2", "offset=9007199254740992"]) {
    const res = await env.req("GET", `/api/v1/follow-ups?${query}`);
    expect(res.status, query).toBe(400);
    expect(await res.json(), query).toEqual({
      error: "invalid-input", reason: "offset: integer >= 0",
    });
  }
});

it("serves distinct complete JSON pages concurrently", async () => {
  const env = makeEnv();
  addFollowUps(env, 10);
  const full = await getFollowUps(env);
  const paths = [0, 3, 6].map((offset) => `/api/v1/follow-ups?limit=3&offset=${offset}`);
  const responses = await Promise.all(paths.map((path) => env.req("GET", path)));
  const pages = await Promise.all(responses.map(async (res, i) => {
    expect(res.status, paths[i]).toBe(200);
    const text = await res.text();
    expect(() => JSON.parse(text), paths[i]).not.toThrow();
    const page = JSON.parse(text) as FollowUpsBody;
    expect(page.priority_proposals).toEqual(full.priority_proposals);
    return page;
  }));
  expect(normalize(pages.flatMap((page) => page.follow_ups))).toEqual(normalize(full.follow_ups.slice(0, 9)));
});

it("keys the public cache on pagination parameters and keeps ignored parameters shared", async () => {
  const env = makeEnv();
  addFollowUps(env, 5);
  const first = await env.req("GET", "/api/v1/follow-ups?limit=2&offset=1");
  expect(first.headers.get("cache-control")).toBe("public, max-age=15");
  const firstBody = await first.json();

  env.clock.advance(4_000);
  const hit = await env.req("GET", "/api/v1/follow-ups?limit=2&offset=1&junk=1");
  expect(hit.headers.get("cache-control")).toBe("public, max-age=11");
  expect(await hit.json()).toEqual(firstBody);

  const other = await env.req("GET", "/api/v1/follow-ups?limit=2&offset=2");
  expect(other.headers.get("cache-control")).toBe("public, max-age=15");
  expect(await other.json()).not.toEqual(firstBody);

  env.clock.advance(2_000);
  const reordered = await env.req("GET", "/api/v1/follow-ups?offset=1&limit=2");
  expect(reordered.headers.get("cache-control")).toBe("public, max-age=9");
  expect(await reordered.json()).toEqual(firstBody);
});

it("filters follow-ups by target (a carried target or the source record) before paging, keyed in the cache", async () => {
  const env = makeEnv();
  const data = env.ctx.repo!.findings[0]!.finding.data;
  const source = data.id as string;
  data.follow_ups = [
    { title: "On state", question: "State?", why: "One.", targets: ["SPC-state"] },
    { title: "On counter", question: "Counter?", why: "Two.", targets: ["SPC-counter"] },
    { title: "On both", question: "Both?", why: "Three.", targets: ["SPC-counter", "SPC-state"] },
  ];
  const full = await getFollowUps(env);
  expect(full.follow_ups).toHaveLength(3);

  const counter = await getFollowUps(env, "/api/v1/follow-ups?target=SPC-counter");
  expect(counter.follow_ups.map((f) => f.title.content)).toEqual([expect.stringContaining("On counter"), expect.stringContaining("On both")]);
  const paged = await getFollowUps(env, "/api/v1/follow-ups?target=SPC-counter&limit=1&offset=1");
  expect(paged.follow_ups.map((f) => f.title.content)).toEqual([expect.stringContaining("On both")]);
  expect((await getFollowUps(env, `/api/v1/follow-ups?target=${source}`)).follow_ups).toHaveLength(3);
  expect((await getFollowUps(env, "/api/v1/follow-ups?target=SPC-none")).follow_ups).toEqual([]);
  expect(normalize(await getFollowUps(env, "/api/v1/follow-ups?target="))).toEqual(normalize(full));

  const bad = await env.req("GET", "/api/v1/follow-ups?target=%2Fetc");
  expect(bad.status).toBe(400);
  expect(await bad.json()).toEqual({ error: "invalid-input", reason: "target: a record or graph node ID" });
});
