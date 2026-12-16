#!/usr/bin/env bun
/**
 * Initialize or refresh additive external pins (`baseline/external/PIN-EXT-<key>.md`)
 * from a parameterized campaign manifest (`campaigns/<slug>/campaign.yaml`).
 *
 * Usage:
 *   bun scripts/campaigns/init.ts campaigns/<slug>/campaign.yaml \
 *     [--repo-dir <pin_key>=/abs/path/to/clone] \
 *     [--date YYYY-MM-DD] \
 *     [--diff-report /tmp/diff-report.json]
 */
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseCampaignYaml, type CampaignConfig, type CampaignTarget } from "../../checker/src/campaigns.ts";

function usage(): never {
  console.error(
    "Usage: bun scripts/campaigns/init.ts <campaigns/<slug>/campaign.yaml> [--repo-dir <pin_key>=<dir>]... [--date YYYY-MM-DD] [--diff-report <path>]",
  );
  process.exit(2);
}

const args = process.argv.slice(2);
if (args.length === 0) usage();

let manifestPath = "";
let datePinned = new Date().toISOString().slice(0, 10);
let diffReportPath: string | null = null;
const repoDirs = new Map<string, string>();

for (let i = 0; i < args.length; i++) {
  const a = args[i]!;
  if (a === "--repo-dir") {
    const val = args[++i];
    if (!val || !val.includes("=")) usage();
    const eq = val.indexOf("=");
    repoDirs.set(val.slice(0, eq), resolve(val.slice(eq + 1)));
  } else if (a === "--date") {
    datePinned = args[++i] ?? usage();
  } else if (a === "--diff-report") {
    diffReportPath = resolve(args[++i] ?? usage());
  } else if (!a.startsWith("--") && !manifestPath) {
    manifestPath = resolve(a);
  } else {
    usage();
  }
}

if (!manifestPath || !existsSync(manifestPath)) {
  console.error(`Campaign manifest not found: ${manifestPath}`);
  process.exit(1);
}

const repoRoot = resolve(import.meta.dir, "../..");
const parsed = parseCampaignYaml(readFileSync(manifestPath, "utf8"), manifestPath);
if (!parsed) process.exit(1);
const campaign: CampaignConfig = parsed.data;

function git(dir: string, gitArgs: string[]): string {
  return execFileSync("git", ["-C", dir, ...gitArgs], { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
}

function pathMatches(rel: string, prefixes: readonly string[] | undefined): boolean {
  if (!prefixes || prefixes.length === 0) return true;
  return prefixes.some((pre) => (pre.endsWith("/") ? rel.startsWith(pre) : rel === pre || rel.startsWith(`${pre}/`)));
}

function collectBlobs(dir: string, t: CampaignTarget): Map<string, string> {
  const raw = git(dir, ["ls-tree", "-r", t.commit]);
  const out = new Map<string, string>();
  for (const line of raw.split("\n")) {
    if (!line) continue;
    const tab = line.indexOf("\t");
    if (tab < 0) continue;
    const meta = line.slice(0, tab).split(/\s+/);
    const kind = meta[1];
    const oid = meta[2];
    const path = line.slice(tab + 1);
    if (kind !== "blob" || !oid) continue;
    if (!pathMatches(path, t.include_paths)) continue;
    if (t.exclude_paths && t.exclude_paths.length > 0 && pathMatches(path, t.exclude_paths)) continue;
    out.set(path, oid);
  }
  return new Map([...out.entries()].sort((a, b) => a[0].localeCompare(b[0])));
}

/**
 * The licence of the pinned commit, read from its licence files with git, so it does not depend on the working tree
 * (the clone this script makes is --no-checkout). Separate MIT and Apache (or CC0) licence files mean a dual licence
 * (issue 44246). The result is a starting value: check it against the repository before committing the pin.
 */
function detectLicense(dir: string, commit: string): string {
  const texts = new Map<string, string>();
  for (const candidate of ["LICENSE", "LICENSE-MIT", "LICENSE-APACHE", "LICENSE.md"]) {
    try {
      texts.set(candidate, git(dir, ["show", `${commit}:${candidate}`]).slice(0, 500));
    } catch {
      // not present at this commit
    }
  }
  const any = (re: RegExp) => [...texts.values()].some((t) => re.test(t));
  // Judge each file by its text, not its name: an empty or unrelated LICENSE-APACHE is not an Apache licence.
  const apache = any(/Apache License/i);
  const mit = any(/MIT License|Permission is hereby granted, free of charge/i);
  const cc0 = any(/CC0|Creative Commons Zero/i);
  if (cc0 && mit) return "CC0-1.0 OR MIT";
  if (apache && mit) return "MIT OR Apache-2.0";
  if (apache) return "Apache-2.0";
  if (mit) return "MIT";
  if (cc0) return "CC0-1.0";
  return "NOASSERTION";
}

function yamlQuote(s: string): string {
  return JSON.stringify(s);
}

function renderPinMarkdown(
  camp: CampaignConfig,
  t: CampaignTarget,
  blobs: Map<string, string>,
  license: string,
): string {
  const pinId = `PIN-EXT-${t.pin_key}`;
  const title = `External campaign (${camp.id}): ${t.repo}${t.branch ? ` (${t.branch})` : ""}`;
  const summary = `External target ${t.repo}${t.branch ? ` branch ${t.branch}` : ""} at commit ${t.commit.slice(0, 12)} for campaign ${camp.id}${t.diff_base ? ` (diff from ${t.diff_base.slice(0, 12)})` : ""}.`.slice(0, 295);
  const role = `External campaign (${camp.id}): ${t.repo}${t.branch ? ` (${t.branch})` : ""}${t.author_filter?.length ? ` [${t.author_filter.join(", ")} diffs]` : ""}`;

  const lines: string[] = [
    "---",
    `id: ${yamlQuote(pinId)}`,
    `type: "baseline-pin"`,
    `title: ${yamlQuote(title)}`,
    `summary: ${yamlQuote(summary)}`,
    `key: ${yamlQuote(t.pin_key)}`,
    `baseline: "EXT"`,
    `role: ${yamlQuote(role)}`,
    `lane: "as-deployed"`,
    `repo: ${yamlQuote(t.repo)}`,
  ];
  if (t.branch) lines.push(`branch: ${yamlQuote(t.branch)}`);
  lines.push(
    `commit: ${yamlQuote(t.commit)}`,
    `object_format: "sha1"`,
    `paths:`,
  );
  for (const [p, oid] of blobs) {
    lines.push(`  ${yamlQuote(p)}: ${yamlQuote(oid)}`);
  }
  lines.push(
    `license: ${yamlQuote(license)}`,
    `family: "A"`,
    `tier: "external-campaign"`,
    `bip_window: "external-campaign"`,
    `constant_time_claim: ${t.constant_time_claim ? "true" : "false"}`,
    `date_pinned: ${yamlQuote(datePinned)}`,
    `changed_since_previous: ${yamlQuote(`Initial external pin for campaign ${camp.id}.`)}`,
    "---",
    "",
    `# ${pinId}: ${title}`,
    "",
    `Pinned external repository target for campaign \`${camp.id}\` (\`campaigns/${camp.id}/campaign.yaml\`). Read-only per protocol F4: zero writes, issues, comments, or pull requests outside \`shrincsnet\`.`,
    "",
    "## Pin",
    "",
    `- Repository: \`${t.repo}\`${t.branch ? ` (branch \`${t.branch}\`)` : ""}`,
    `- Commit: \`${t.commit}\` (SHA-1)`,
  );
  if (t.diff_base) lines.push(`- Evaluation diff base: \`${t.diff_base}\``);
  if (t.author_filter?.length) lines.push(`- Author focus: ${t.author_filter.map((a) => `\`${a}\``).join(", ")}`);
  lines.push(
    `- Verified file blobs: ${blobs.size}`,
    `- Constant-time claim: ${t.constant_time_claim ? "yes" : "no (timing side-channel claims are out of scope while false)"}`,
    "",
    "## Permalinks",
    "",
    `- Repository at the pinned commit: https://github.com/${t.repo}/tree/${t.commit}`,
    "",
  );
  return lines.join("\n");
}

const tempDirs: string[] = [];
const repoCacheByUrl = new Map<string, string>();
const diffReport: Record<string, unknown> = { campaign: campaign.id, targets: [] as unknown[] };

try {
  mkdirSync(join(repoRoot, "baseline", "external"), { recursive: true });
  for (const t of campaign.targets) {
    let dir = repoDirs.get(t.pin_key);
    if (!dir) {
      dir = repoCacheByUrl.get(t.repo);
    }
    if (!dir) {
      const tmp = mkdtempSync(join(tmpdir(), "shrincs-campaign-init-"));
      tempDirs.push(tmp);
      const cloneDir = join(tmp, "repo");
      execFileSync("git", ["clone", "--no-checkout", `https://github.com/${t.repo}.git`, cloneDir], { stdio: "inherit" });
      dir = cloneDir;
      repoCacheByUrl.set(t.repo, dir);
    }

    const blobs = collectBlobs(dir, t);
    const license = detectLicense(dir, t.commit);
    const outPath = join(repoRoot, "baseline", "external", `PIN-EXT-${t.pin_key}.md`);
    writeFileSync(outPath, renderPinMarkdown(campaign, t, blobs, license), "utf8");
    console.log(`Wrote ${outPath} (${blobs.size} verified blobs, license=${license})`);

    if (diffReportPath && t.diff_base) {
      const logArgs = ["log", `${t.diff_base}..${t.commit}`, "--format=%H\t%an\t%ad\t%s", "--date=short"];
      const commits = git(dir, logArgs)
        .trim()
        .split("\n")
        .filter(Boolean)
        .map((line) => {
          const [sha, author, date, subject] = line.split("\t");
          return { sha, author, date, subject };
        });
      const stat = git(dir, ["diff", "--numstat", `${t.diff_base}..${t.commit}`])
        .trim()
        .split("\n")
        .filter(Boolean)
        .map((line) => {
          const [add, del, file] = line.split("\t");
          return { file, add: Number(add), del: Number(del) };
        });
      (diffReport.targets as unknown[]).push({ pin_key: t.pin_key, repo: t.repo, commit: t.commit, diff_base: t.diff_base, commits, files: stat });
    }
  }
  if (diffReportPath) {
    writeFileSync(diffReportPath, `${JSON.stringify(diffReport, null, 2)}\n`, "utf8");
    console.log(`Wrote diff report to ${diffReportPath}`);
  }
} finally {
  for (const d of tempDirs) rmSync(d, { recursive: true, force: true });
}
