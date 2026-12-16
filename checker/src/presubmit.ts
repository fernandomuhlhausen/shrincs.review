// `presubmit` (issue 13531): the PR-level rules of `shrincs-gate`, run on a local branch before the PR is opened.
// It reads the branch's commits and changed files from git and calls `checkPr`, the function the gate calls, so a
// wrong branch name, title, form field, commit count, trailer or path is found before the PR exists.
// What it cannot check is listed in NOT_CHECKED: those rules need the Task API or other people.
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { checkFindingMissionScope } from "./finding-scope.ts";
import { checkFollowUpCap, checkFollowUpCreated } from "./follow-ups.ts";
import { parseFrontMatter } from "./frontmatter.ts";
import { err, type Issue } from "./issues.ts";
import { TASK_KINDS, type TaskKind } from "./model.ts";
import type { Policy } from "./policy.ts";
import { checkPr, parseBranch, parsePrForm, type CommitInput, type PrFile } from "./pr.ts";

/** Rules of the gate that a local run cannot see. Printed after every run so a pass is not read as more than it is. */
export const NOT_CHECKED = [
  "the lease: that it is yours, valid, and of the task kind used for the path rules (Task API)",
  "ID reservations: every new FND-, REV-, GRV- or other sequential ID must come from the lease or POST /api/v1/ids/reserve",
  "your tier and open pull request limit, and approvals",
] as const;

export interface PresubmitInput {
  branch: string;
  title: string;
  body: string;
  commits: CommitInput[];
  files: PrFile[];
  /** Text of added and changed text files (path to text), for the follow-up rules. */
  contents: Record<string, string>;
  /** The task's kind, for the path rules. Undefined: the path rules of the kind are not applied. */
  taskKind?: TaskKind;
  /** Clock (ISO 8601) for the follow-up `created` bound; defaults to the current time. */
  now?: string;
}

export interface PresubmitResult {
  errors: Issue[];
  /** Plain lines about what this run left out. */
  notes: string[];
}

/** The gate's PR-level decision inputs that exist before the PR does. Pure: no git, no network. */
export function presubmit(input: PresubmitInput, policy: Policy): PresubmitResult {
  const errors: Issue[] = [];
  const notes: string[] = [];
  if (input.body.trim() === "") errors.push(err("PR body", "pr.no-form", "the PR body is blank; fill in the PR form of your task-kind template"));
  const r = checkPr({
    branch: input.branch, title: input.title, body: input.body, commits: input.commits, files: input.files,
    form: parsePrForm(input.body), taskKind: input.taskKind, taskKindUnverified: input.taskKind === undefined,
    contents: input.contents,
  }, policy);
  errors.push(
    ...r.issues,
    ...checkFollowUpCap(input.contents, policy),
    ...checkFollowUpCreated(input.contents, input.files, input.now ?? new Date().toISOString()),
    ...checkFindingMissionScope(input.contents, input.files, policy, { branch: r.branch }),
  );
  const kind = r.branch?.kind;
  if (input.taskKind === undefined && (kind === "deliverable" || kind === "finding" || kind === "review")) {
    notes.push("path rules of the task kind were not applied: the task kind is unknown here. Pass --kind=<task kind> (the kind of your lease's task).");
  }
  return { errors: errors.filter((i) => i.level === "error"), notes };
}

export class PresubmitUsageError extends Error {}

function git(root: string, args: string[]): Buffer {
  const r = spawnSync("git", args, { cwd: root, maxBuffer: 256 * 1024 * 1024 });
  if (r.status !== 0) throw new PresubmitUsageError(`git ${args.slice(0, 2).join(" ")} failed: ${(r.stderr?.toString() || r.error?.message || "").trim()}`);
  return r.stdout;
}

const TEXT = /\.(?:md|ya?ml|json|txt|lean|v|toml|csv)$/;
const STATUS: Record<string, PrFile["status"]> = { A: "added", C: "added", D: "removed", M: "modified", T: "modified", R: "renamed" };

/** Changed files between two commits as the gate sees them: status, size, binary or not, and non-regular entries. */
export function changedFiles(root: string, from: string, to: string): { files: PrFile[]; contents: Record<string, string> } {
  const raw = git(root, ["diff", "--raw", "-z", "-M", "--no-abbrev", from, to]).toString("utf8").split("\0");
  const files: PrFile[] = [];
  const contents: Record<string, string> = {};
  for (let i = 0; i < raw.length - 1;) {
    const m = /^:\d{6} (\d{6}) [0-9a-f]+ ([0-9a-f]+) ([A-Z])\d*$/.exec(raw[i++] ?? "");
    if (!m) throw new PresubmitUsageError("cannot read the output of git diff --raw");
    const [, mode, blob, letter] = m as unknown as [string, string, string, string];
    const first = raw[i++] ?? "";
    const renamed = letter === "R" || letter === "C";
    const path = renamed ? raw[i++] ?? "" : first;
    const entry: PrFile = { path, status: STATUS[letter] ?? "modified" };
    if (letter === "R") entry.previous = first;
    if (entry.status !== "removed") {
      if (mode === "120000") entry.tree = "special";
      else if (mode === "160000") entry.tree = "missing";
      else {
        if (mode === "100755") entry.executable = true;
        const data = git(root, ["cat-file", "blob", blob]);
        entry.bytes = data.length;
        entry.binary = data.subarray(0, 8000).includes(0);
        if (!entry.binary && TEXT.test(path)) contents[path] = data.toString("utf8");
      }
    }
    files.push(entry);
  }
  return { files, contents };
}

export interface PresubmitGitOptions {
  root: string;
  title: string;
  body: string;
  /** The name the PR's head branch will have; defaults to the checked-out branch. */
  branch?: string;
  /** The ref the PR will target; defaults to `origin/main`. */
  base?: string;
  kind?: string;
}

/** Read the branch from git at `root` and run `presubmit` on it. */
export function presubmitFromGit(o: PresubmitGitOptions, policy: Policy): PresubmitResult {
  // The commits and files are always those of the checked-out commit; `branch` only says what the PR's head branch
  // will be called.
  const branch = o.branch ?? git(o.root, ["rev-parse", "--abbrev-ref", "HEAD"]).toString("utf8").trim();
  const base = o.base ?? "origin/main";
  const head = "HEAD";
  let mergeBase: string;
  try {
    mergeBase = git(o.root, ["merge-base", base, head]).toString("utf8").trim();
  } catch (e) {
    throw new PresubmitUsageError(`cannot compare the checked-out commit with ${base} (${(e as Error).message}); fetch main first or pass --base=<ref>`);
  }
  if (o.kind !== undefined && !(TASK_KINDS as readonly string[]).includes(o.kind)) throw new PresubmitUsageError(`unknown task kind ${o.kind}`);
  const shas = git(o.root, ["rev-list", "--reverse", `${mergeBase}..${head}`]).toString("utf8").split("\n").filter(Boolean);
  const commits = shas.map((sha) => ({ sha, message: git(o.root, ["log", "-1", "--format=%B", sha]).toString("utf8") }));
  const { files, contents } = changedFiles(o.root, mergeBase, head);
  return presubmit({ branch, title: o.title, body: o.body, commits, files, contents, taskKind: (o.kind as TaskKind | undefined) ?? taskKindOf(o.root, branch) }, policy);
}

/** The kind of the branch's task, when the repository holds the task file (`tasks/<TASK-id>.md`). */
function taskKindOf(root: string, branch: string): TaskKind | undefined {
  const task = parseBranch(branch)?.task;
  const path = task ? join(root, "tasks", `${task}.md`) : undefined;
  if (!path || !existsSync(path)) return undefined;
  try {
    const kind = parseFrontMatter(readFileSync(path, "utf8"), path).data.kind;
    return (TASK_KINDS as readonly string[]).includes(kind as string) ? (kind as TaskKind) : undefined;
  } catch {
    return undefined;
  }
}
