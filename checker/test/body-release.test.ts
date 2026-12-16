// The CLI's validate runs per-record checks while loading, drops all bodies, and compacts front matter to only the
// fields cross-record checks read (streamChecksWhileLoading). It must report the exact same issues in the same order
// as validating the full loaded tree.
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as Effect from "effect/Effect";
import { stringify } from "yaml";
import { afterEach, expect, it } from "vitest";
import { FrontMatterError, parseFrontMatter } from "../src/frontmatter.ts";
import type { Issue } from "../src/issues.ts";
import { loadRepo } from "../src/loader.ts";
import { loadPolicy } from "../src/policy.ts";
import { checkoutLayer, loadCheckout, loadPinData } from "../src/repo-load.ts";
import { compactFrontMatter, recordsWithKinds, streamChecksWhileLoading, validateContent } from "../src/validate.ts";
import { COMMIT, ROOT, agent, conRec, findingData, pinRec, spcRec } from "./fixtures.ts";

const roots: string[] = [];
afterEach(() => {
  for (const r of roots.splice(0)) rmSync(r, { recursive: true, force: true });
});

const words = (n: number) => Array.from({ length: n }, (_, i) => `w${i}`).join(" ");
const attributed = (n: number) =>
  `> ${words(n)}\n>\n> Quoted from \`SHRINCS/shrincs-bip\` at commit \`${COMMIT}\`, \`SHRINCS.md\` lines \`1–2\`. Licensed as stated in that document: \`LicenseRef-unlisted\`. Not copied into this repository.\n`;

function checkout(): string {
  const root = mkdtempSync(join(tmpdir(), "stream-check-"));
  roots.push(root);
  cpSync(join(ROOT, "policy"), join(root, "policy"), { recursive: true });
  const write = (path: string, data: unknown, body: string) => {
    mkdirSync(join(root, path, ".."), { recursive: true });
    writeFileSync(join(root, path), `---\n${stringify(data)}---\n${body}`);
  };
  mkdirSync(join(root, "baseline"), { recursive: true });
  writeFileSync(join(root, "baseline", "CURRENT"), "R0\n");
  const pin = pinRec();
  write(pin.path, pin.data, "Pin.\n");
  // Malformed pin must be skipped by loadPinData and reported by loadCheckout.
  writeFileSync(join(root, "baseline", "R0", "PIN-R0-bad.md"), "not front matter\n");
  // 290 attributed words are within the pin's permissive class only if the quote lint sees the pin (the stated licence
  // is in no class, so without the pin the strictest applies); 301 are not.
  write("graph/spec/SPC-root.md", spcRec("root").data, `Intro.\n\n${attributed(290)}\n<!-- hidden -->\n\n${attributed(301)}`);
  const subagents = [{ model: "openai/gpt-6.1-sol", role: "cross-check" }, { model: "deepseek-v4p1-flash-1017" }];
  write("graph/concepts/CON-a.md", conRec("a", { agent: { ...agent("autopilot"), subagents } }).data, "Checked by gpt-6.1-sol.\nbc1q" + "q".repeat(40) + "\n");
  write("findings/FND-000001/finding.md", findingData("FND-000001", { created: "2026-12-20" }), "No plain sections here.\n");
  // Disallowed follow_ups on a task must survive compaction so follow-up.not-allowed still fires.
  write("tasks/TASK-000002.md", {
    id: "TASK-000002",
    type: "task",
    title: "Task with disallowed follow_ups",
    summary: "Long summary that should be dropped after per-record validation.",
    kind: "area-review",
    created: "2026-12-10",
    links: [{ type: "about", target: "CON-a", note: "note to drop" }],
    follow_ups: [{ title: "x", question: "q?", targets: ["CON-a"] }],
  }, "Task body.\n");
  mkdirSync(join(root, "tasks"), { recursive: true });
  writeFileSync(join(root, "tasks", "TASK-1.md"), "no front matter\n");
  return root;
}

it("reports the same issues in the same order as validating the full loaded tree", async () => {
  const root = checkout();
  const policy = loadPolicy(root);
  const kept: Issue[] = [];
  kept.push(...validateContent(loadRepo(root, kept), policy));

  const released: Issue[] = [];
  const streamed = streamChecksWhileLoading(await Effect.runPromise(loadPinData(root).pipe(Effect.provide(checkoutLayer))), policy);
  const repo = await Effect.runPromise(loadCheckout(root, { issues: released, order: "cli", onRecord: streamed.onRecord }).pipe(Effect.provide(checkoutLayer)));
  released.push(...validateContent(repo, policy, { prechecked: streamed.results, pinIssuesByPath: streamed.pinIssuesByPath }));

  expect(released).toEqual(kept);
  const rules = kept.map((i) => i.rule);
  for (const rule of ["schema.front-matter", "quote.too-long", "content.html-comment", "content.mainnet-address", "agent.subagent-undescribed", "finding.plain-sections", "follow-up.not-allowed"]) {
    expect(rules).toContain(rule);
  }
  expect(kept.filter((i) => i.rule === "quote.too-long")).toHaveLength(1);
  // Every body (including findings) is dropped, and bulky per-record front-matter fields are stripped.
  for (const [, rec] of recordsWithKinds(repo)) expect(rec.body).toBe("");
  const task = repo.tasks.find((t) => t.data.id === "TASK-000002")!;
  expect((task.data as unknown as Record<string, unknown>).summary).toBeUndefined();
});

it("the CLI's JSON output is the kept-body result", () => {
  const root = checkout();
  const kept: Issue[] = [];
  kept.push(...validateContent(loadRepo(root, kept), loadPolicy(root)));
  const run = spawnSync("bun", [join(ROOT, "checker/src/cli.ts"), "validate", root, "--json"], {
    encoding: "utf8",
    env: { ...process.env, SHRINCS_VALIDATE_CONCURRENCY: "off" },
  });
  expect(run.status).toBe(1);
  expect(JSON.parse(run.stdout)).toEqual({ errors: kept.filter((i) => i.level === "error"), flags: kept.filter((i) => i.level === "flag") });
});

it("a pin list that differs from the load's would change the quote result (the test above is sensitive to it)", async () => {
  const root = checkout();
  const policy = loadPolicy(root);
  const streamed = streamChecksWhileLoading([], policy);
  const repo = await Effect.runPromise(loadCheckout(root, { issues: [], order: "cli", onRecord: streamed.onRecord }).pipe(Effect.provide(checkoutLayer)));
  expect(validateContent(repo, policy, { prechecked: streamed.results, pinIssuesByPath: streamed.pinIssuesByPath }).filter((i) => i.rule === "quote.too-long")).toHaveLength(2);
});

it("an exception thrown by onRecord fails the load instead of becoming a schema.front-matter issue", async () => {
  const root = checkout();
  const issues: Issue[] = [];
  await expect(
    Effect.runPromise(
      loadCheckout(root, {
        issues,
        order: "cli",
        onRecord: () => {
          throw new Error("hook boom");
        },
      }).pipe(Effect.provide(checkoutLayer)),
    ),
  ).rejects.toThrow("hook boom");
  expect(issues.map((i) => i.message)).not.toContain("hook boom");
});

it("parseFrontMatter still rejects duplicate keys, aliases and non-mapping roots under the fast YAML path", () => {
  expect(() => parseFrontMatter("---\na: 1\na: 2\n---\nbody\n", "dup.md")).toThrow(FrontMatterError);
  expect(() => parseFrontMatter("---\nnested:\n  x: 1\n  x: 2\n---\nbody\n", "dup-nested.md")).toThrow(FrontMatterError);
  expect(() => parseFrontMatter("---\na: &ref [1]\nb: *ref\n---\nbody\n", "alias.md")).toThrow(FrontMatterError);
  expect(() => parseFrontMatter("---\n- a\n- b\n---\nbody\n", "seq.md")).toThrow(FrontMatterError);
});

it("compactFrontMatter preserves task on graveyard records (issue #36245)", () => {
  const compacted = compactFrontMatter("graveyard", {
    id: "GRV-000100",
    type: "graveyard",
    kind: "null-result",
    subject: "SPC-x",
    task: "TASK-900123",
    lease: "LSE-000933",
    what_was_tried: "long text to strip",
  }) as Record<string, unknown>;
  expect(compacted.task).toBe("TASK-900123");
  expect(compacted.what_was_tried).toBeUndefined();
});
