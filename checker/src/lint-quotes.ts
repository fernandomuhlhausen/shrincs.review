// Quotation limits (REQ-314, REQ-1106, 02 §3.3, policy/quotes.yaml).
// A quote is a Markdown blockquote (or fenced code block) followed immediately by a Template A or B attribution.
import { err, flag, type Issue } from "./issues.ts";
import type { PinFrontMatter } from "./model.ts";

export interface QuoteClass {
  per_quote: number;
  per_node: number;
  licenses: string[];
}

export interface QuotesPolicy {
  version: string;
  classes: Record<string, QuoteClass>;
}

export interface Quote {
  line: number; // 1-based line where the quote starts
  words: number;
  template: "A" | "B";
  license: string; // as resolved: pin license, or the license named in Template A, or CC-BY-4.0
  pin?: string;
  className: string;
}

const TEMPLATE_A = /^\s*Quoted from\b/i;
const TEMPLATE_B = /licensed under CC BY 4\.0/i;
const HEXISH = /^(?:0x)?[0-9a-fA-F]{8,}[,.;:]?$/;

/** Prose words: whitespace-separated tokens containing a letter or digit; long hex strings do not count (REQ-314). */
export function countWords(text: string): number {
  let n = 0;
  for (const tok of text.split(/\s+/)) if (/[\p{L}\p{N}]/u.test(tok) && !HEXISH.test(tok.replace(/[`*_]/g, ""))) n++;
  return n;
}

function attributionTemplate(text: string): "A" | "B" | undefined {
  if (TEMPLATE_B.test(text)) return "B";
  if (TEMPLATE_A.test(text)) return "A";
  return undefined;
}

/**
 * The upstream paths a Template A attribution names: the backticked path after the commit and the permalink's
 * `/blob/<commit>/<path>`. Both are returned so that a quote naming two different files is judged by both.
 */
export function quotedPaths(attr: string): string[] {
  const out = new Set<string>();
  const ticks = [...attr.matchAll(/`([^`]+)`/g)].map((m) => m[1] ?? "");
  // Template A: `owner/repo`, `commit`, `path`, `lines`.
  if (ticks.length >= 3 && /^[0-9a-f]{7,64}$/.test(ticks[1] ?? "") && ticks[2]) out.add(ticks[2].trim());
  for (const m of attr.matchAll(/\/blob\/[0-9a-f]{7,64}\/([^\s#?<>)\]]+)/g)) {
    const raw = (m[1] ?? "").replace(/[.,;:]+$/, "");
    try {
      out.add(decodeURIComponent(raw));
    } catch {
      out.add(raw);
    }
  }
  return [...out].filter((p) => p.length > 0);
}

function resolveLicense(attr: string, template: "A" | "B", pins: PinFrontMatter[]): { license: string; pin?: string } {
  if (template === "B") return { license: "CC-BY-4.0" };
  const sha = /\b([0-9a-f]{7,64})\b/.exec(attr.replace(/`/g, " "))?.[1];
  const matches = sha ? pins.filter((p) => typeof p.commit === "string" && p.commit.startsWith(sha)) : [];
  if (matches.length > 0) {
    // Several pins can share a commit (one per file group): judge the quote by the pin that lists the quoted file.
    // A pin with license_paths licenses only those files; any other file, or a quote that names none, is unlicensed.
    const files = quotedPaths(attr);
    const lists = (p: PinFrontMatter) => files.length > 0 && files.every((f) => f in (p.paths ?? {}));
    const pin = matches.find(lists) ?? matches[0]!;
    const covered = pin.license_paths === undefined || (files.length > 0 && files.every((f) => pin.license_paths!.includes(f)));
    return { license: covered ? String(pin.license) : "none", pin: pin.id };
  }
  const stated = statedLicense(attr);
  if (!stated || /no license/i.test(stated)) return { license: "none" };
  return { license: stated };
}

const STATED_PREFIX = /Licensed as stated in that document:/gi;
const STATED_MAX = 512;

/**
 * The value after "Licensed as stated in that document:", up to a backtick or a sentence-ending full stop. Scanned by
 * hand, in linear time: a regex here backtracks cubically on long runs of spaces, and contributor text reaches it
 * through the MCP `validate_draft` tool.
 */
export function statedLicense(attr: string): string | undefined {
  STATED_PREFIX.lastIndex = 0;
  for (let m = STATED_PREFIX.exec(attr); m; m = STATED_PREFIX.exec(attr)) {
    let rest = attr.slice(STATED_PREFIX.lastIndex, STATED_PREFIX.lastIndex + STATED_MAX).trimStart();
    if (rest.startsWith("`")) rest = rest.slice(1);
    // A full stop ends the value only at the end of a sentence, so "CC0-1.0 OR MIT" keeps its version number.
    const end = rest.search(/`|\.(?=\s|$)/);
    const value = end < 0 ? rest : rest.slice(0, end);
    const after = end < 0 ? "" : rest.slice(end);
    if (value && /^`?\s*(?:\.|$)/.test(after)) return value.trim();
  }
  return undefined;
}

/** Class for a license. Licenses the policy does not list fall into the strictest class (ADR-1004). */
export function classFor(license: string, policy: QuotesPolicy): string {
  for (const [name, c] of Object.entries(policy.classes)) if (c.licenses.includes(license)) return name;
  let strictest = "";
  let min = Infinity;
  for (const [name, c] of Object.entries(policy.classes)) if (c.per_quote < min) [min, strictest] = [c.per_quote, name];
  return strictest;
}

interface Block {
  start: number;
  end: number; // exclusive line index
  text: string[];
  kind: "quote" | "code";
}

function blocks(lines: string[]): Block[] {
  const out: Block[] = [];
  for (let i = 0; i < lines.length; ) {
    const ln = lines[i] ?? "";
    const fence = /^ {0,3}(`{3,}|~{3,})(.*)$/.exec(ln);
    if (fence && !(fence[1]![0] === "`" && (fence[2] ?? "").includes("`"))) {
      const open = fence[1]!;
      const closeRe = new RegExp(`^ {0,3}${open[0]}{${open.length},}[ \\t]*$`);
      let j = i + 1;
      while (j < lines.length && !closeRe.test(lines[j] ?? "")) j++;
      out.push({ start: i, end: Math.min(j + 1, lines.length), text: lines.slice(i + 1, j), kind: "code" });
      i = j + 1;
      continue;
    }
    if (/^ {0,3}>/.test(ln)) {
      let j = i;
      while (j < lines.length && /^ {0,3}>/.test(lines[j] ?? "")) j++;
      out.push({ start: i, end: j, text: lines.slice(i, j).map((l) => l.replace(/^ {0,3}> ?/, "")), kind: "quote" });
      i = j;
      continue;
    }
    i++;
  }
  return out;
}

const HAS_QUOTE_OR_FENCE = /^ {0,3}(?:>|`{3,}|~{3,})/m;

/** Find attributed quotes in a Markdown body. */
export function findQuotes(body: string, pins: PinFrontMatter[], policy: QuotesPolicy): { quotes: Quote[]; unattributed: { line: number; words: number }[] } {
  if (!HAS_QUOTE_OR_FENCE.test(body)) return { quotes: [], unattributed: [] };
  const lines = (body.includes("\r") ? body.replace(/\r\n/g, "\n") : body).split("\n");
  const quotes: Quote[] = [];
  const unattributed: { line: number; words: number }[] = [];
  for (const b of blocks(lines)) {
    let content = b.text;
    let attr: string | undefined;
    if (b.kind === "quote") {
      // Attribution as the last paragraph inside the blockquote.
      let k = content.length - 1;
      while (k >= 0 && content[k]?.trim() === "") k--;
      let p = k;
      while (p > 0 && content[p - 1]?.trim() !== "") p--;
      const lastPara = content.slice(p, k + 1).join(" ");
      if (p > 0 && attributionTemplate(lastPara)) {
        attr = lastPara;
        content = content.slice(0, p);
      }
    }
    if (!attr) {
      // Attribution immediately after the block (next non-blank line, at most one blank line between).
      let n = b.end;
      if ((lines[n] ?? "").trim() === "") n++;
      const next = (lines[n] ?? "").replace(/^ {0,3}> ?/, "");
      if (attributionTemplate(next)) attr = next;
    }
    if (!attr) {
      if (b.kind === "quote") unattributed.push({ line: b.start + 1, words: countWords(content.join("\n")) });
      continue;
    }
    const words = countWords(content.join("\n"));
    const template = attributionTemplate(attr) ?? "A";
    const { license, pin } = resolveLicense(attr, template, pins);
    // The class comes from a maintainer-written pin record, never from a licence the attribution merely states: an
    // unpinned Template A quote is held to the unlicensed limits whatever licence it claims (owner decision
    // 2026-12-16, PR 50295 review). Template B (CC BY 4.0) is restricted either way.
    const className = pin || template === "B" ? classFor(license, policy) : classFor("none", policy);
    quotes.push({ line: b.start + 1, words, template, license, pin, className });
  }
  return { quotes, unattributed };
}

/** Check per-quote and per-node limits by license class. Errors for over-limit and wrong template. */
export function lintQuotes(body: string, path: string, pins: PinFrontMatter[], policy: QuotesPolicy): Issue[] {
  const out: Issue[] = [];
  const { quotes, unattributed } = findQuotes(body, pins, policy);
  const totals = new Map<string, number>();
  for (const q of quotes) {
    const c = policy.classes[q.className];
    if (!c) continue;
    if (q.words > c.per_quote) {
      const unpinned = !q.pin && q.template === "A" && classFor(q.license, policy) !== q.className
        ? "; the quoted commit matches no pin record, so its stated licence does not count: cite a pinned commit to quote more"
        : "";
      out.push(err(path, "quote.too-long", `line ${q.line}: quotation of ${q.words} words exceeds ${c.per_quote} for ${q.license} material${unpinned} (REQ-314)`));
    }
    if (q.license === "CC-BY-4.0" && q.template !== "B") out.push(err(path, "quote.template", `line ${q.line}: CC BY 4.0 material needs Template B`));
    totals.set(q.className, (totals.get(q.className) ?? 0) + q.words);
  }
  for (const [name, total] of totals) {
    const c = policy.classes[name];
    if (c && total > c.per_node) out.push(err(path, "quote.node-limit", `${total} quoted words of ${name} material exceed ${c.per_node} per node (REQ-314, REQ-1106)`));
  }
  if (unattributed.length > 0) {
    const strict = Math.min(...Object.values(policy.classes).map((c) => c.per_quote));
    for (const u of unattributed) {
      if (u.words > strict) out.push(flag(path, "quote.unattributed", `line ${u.line}: blockquote of ${u.words} words has no Template A/B attribution`));
    }
  }
  return out;
}
