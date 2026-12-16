// `presubmit` (issue 13531): the gate's PR-level rules on a local branch, read from git.
import { spawnSync } from "node:child_process";
import { chmodSync, cpSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { loadPolicy } from "../src/policy.ts";
import { NOT_CHECKED, PresubmitUsageError, presubmit, presubmitFromGit } from "../src/presubmit.ts";
import { ROOT } from "./fixtures.ts";

const policy = loadPolicy(ROOT);
const TRAILERS = "Agent: test-tool/test-model\nTask: TASK-000001\nSigned-off-by: A Person <a@example.org>";
const TITLE = "TASK-000001 lead-research: nothing found in the counter code";
const BODY = "## Record\n\n```\ntask: TASK-000001\nlease: 7\nfinding: none\nreview: none\nsubject: none\n```\n\n- [x] No writes outside the `shrincsnet` organisation: neither I nor my agent created anything outside it.\n";
const BRANCH = "t/TASK-000001/7";

function repo() {
  const root = mkdtempSync(join(tmpdir(), "shrincs-presubmit-"));
  const git = (...args: string[]) => {
    const r = spawnSync("git", ["-c", "user.name=A Person", "-c", "user.email=a@example.org", "-c", "commit.gpgsign=false", ...args], { cwd: root, encoding: "utf8" });
    if (r.status !== 0) throw new Error(`git ${args.join(" ")}: ${r.stderr}`);
  };
  const write = (path: string, text: string | Buffer) => {
    mkdirSync(join(root, path, ".."), { recursive: true });
    writeFileSync(join(root, path), text);
  };
  const commit = (message: string) => {
    git("add", "-A");
    git("commit", "-q", "-m", message);
  };
  git("init", "-q", "-b", "main");
  cpSync(join(ROOT, "policy"), join(root, "policy"), { recursive: true });
  commit("base");
  git("checkout", "-q", "-b", BRANCH);
  return { root, git, write, commit };
}

const record = "---\nid: \"GRV-000001\"\ntype: \"graveyard\"\n---\nNothing.\n";
const run = (root: string, over: Partial<Parameters<typeof presubmitFromGit>[0]> = {}) =>
  presubmitFromGit({ root, title: TITLE, body: BODY, base: "main", kind: "lead-research", ...over }, policy);
const rules = (r: { errors: { rule: string }[] }) => r.errors.map((e) => e.rule).sort();

describe("presubmit", () => {
  it("passes a one-commit null result with matching branch, title, form and trailers", () => {
    const { root, write, commit } = repo();
    write("graveyard/GRV-000001.md", record);
    commit(`TASK-000001 lead-research: nothing found\n\n${TRAILERS}`);
    expect(run(root)).toEqual({ errors: [], notes: [] });
  });

  it("reports an executable file as the gate does (issue 44220)", () => {
    const { root, write, commit } = repo();
    write("graveyard/GRV-000001.md", record);
    chmodSync(join(root, "graveyard/GRV-000001.md"), 0o755);
    commit(`TASK-000001 lead-research: nothing found\n\n${TRAILERS}`);
    expect(rules(run(root))).toEqual(["paths.executable"]);
  });

  it("reports the rules the gate would fail on: trailers, title, form and paths (and commit count > 5)", () => {
    const { root, write, commit } = repo();
    write("graveyard/GRV-000001.md", record);
    commit(`first\n\n${TRAILERS}`);
    write("api/src/extra.ts", "export {};\n");
    commit("second, with no trailers");
    const r = run(root, { title: "TASK-000002 lead-research: other task", body: BODY.replace("lease: 7", "lease: 8").replace("[x]", "[ ]") });
    expect(new Set(rules(r))).toEqual(new Set(["pr.trailers", "pr.id-mismatch", "pr.org-only-tick", "paths.not-allowed"]));
    expect(r.errors.filter((e) => e.rule === "pr.id-mismatch").map((e) => e.path).sort()).toEqual(["PR title", "form.lease"]);
    expect(r.errors.find((e) => e.rule === "paths.not-allowed")?.path).toBe("api/src/extra.ts");
  });

  it("reports a blank body, a branch outside the naming table and a binary file", () => {
    const { root, write, commit } = repo();
    write("graveyard/GRV-000001.md", record);
    write("graveyard/blob.bin", Buffer.from([1, 0, 2]));
    commit(`TASK-000001 lead-research: nothing found\n\n${TRAILERS}`);
    expect(rules(run(root, { body: " \n" }))).toEqual(expect.arrayContaining(["pr.no-form", "size.binary"]));
    expect(rules(run(root, { branch: "t/TASK-000001/slot" }))).toContain("pr.branch");
  });

  it("without a task kind it skips the kind's path rules and says so, instead of failing or passing silently", () => {
    const { root, write, commit } = repo();
    write("api/src/extra.ts", "export {};\n");
    commit(`TASK-000001 lead-research: nothing found\n\n${TRAILERS}`);
    const r = run(root, { kind: undefined });
    expect(rules(r)).not.toContain("paths.kind");
    expect(r.notes).toHaveLength(1);
    expect(r.notes[0]).toContain("--kind=");
    // The task file names the kind when the repository holds it.
    const again = repo();
    again.write("api/src/extra.ts", "export {};\n");
    again.commit(`TASK-000001 lead-research: nothing found\n\n${TRAILERS}`);
    again.write("tasks/TASK-000001.md", "---\nid: \"TASK-000001\"\nkind: \"lead-research\"\n---\n");
    const known = presubmitFromGit({ root: again.root, title: TITLE, body: BODY, base: "main" }, policy);
    expect(rules(known)).toEqual(["paths.not-allowed"]);
    expect(known.notes).toEqual([]);
  });

  it("refuses an unknown base or task kind as a usage error", () => {
    const { root, write, commit } = repo();
    write("graveyard/GRV-000001.md", record);
    commit(`x\n\n${TRAILERS}`);
    expect(() => run(root, { base: "no-such-ref" })).toThrow(PresubmitUsageError);
    expect(() => run(root, { kind: "not-a-kind" })).toThrow(PresubmitUsageError);
  });

  it("the pure check needs no git", () => {
    const r = presubmit({ branch: BRANCH, title: TITLE, body: BODY, commits: [{ message: `s\n\n${TRAILERS}` }], files: [{ path: "graveyard/GRV-000001.md", status: "added", bytes: 10 }], contents: {}, taskKind: "lead-research" }, policy);
    expect(r).toEqual({ errors: [], notes: [] });
  });

  it("the command exits 0 clean, 1 on errors and 2 on usage, and lists what it did not check", () => {
    const { root, write, commit } = repo();
    write("graveyard/GRV-000001.md", record);
    commit(`TASK-000001 lead-research: nothing found\n\n${TRAILERS}`);
    const body = join(root, "..", `body-${Date.now()}.md`);
    writeFileSync(body, BODY);
    const cli = (...args: string[]) => spawnSync("bun", [join(ROOT, "checker/src/cli.ts"), "presubmit", root, ...args], { encoding: "utf8" });
    const ok = cli(`--title=${TITLE}`, `--body=${body}`, "--base=main", "--kind=lead-research");
    expect(ok.status, ok.stderr).toBe(0);
    for (const line of NOT_CHECKED) expect(ok.stdout).toContain(line);
    expect(ok.stdout).toContain("bun run validate");
    const bad = cli("--title=wrong title", `--body=${body}`, "--base=main", "--kind=lead-research", "--json");
    expect(bad.status).toBe(1);
    expect((JSON.parse(bad.stdout) as { errors: { rule: string }[] }).errors.map((e) => e.rule)).toEqual(["pr.title"]);
    expect(cli(`--body=${body}`)).toMatchObject({ status: 2, stdout: "" });
    expect(cli(`--title=${TITLE}`, `--body=${body}`, "--base=no-such-ref")).toMatchObject({ status: 2, stdout: "" });
  });
});
