// Onboarding facts shown beside the join line and on /join (ADR 0019). Numbers come from policy/tiers.yaml at build time.
import { policy } from "./data.ts";
import { EXCEPTION_ISSUE_URL, GITHUB_APP } from "./config.ts";
import { entryBarText, newAccountText, type EntryBar, type NewAccountRule } from "./entry-bar.ts";

export const entryBar = (policy.tiers as unknown as { entry_bar: EntryBar }).entry_bar;
export const recheckPerDay = (policy.tiers as unknown as { recheck_per_day?: number }).recheck_per_day ?? 1;

/** One plain-English sentence stating the entry bar in force. */
export const entryBarSentence = (): string => entryBarText(entryBar);
/** The new-account allowance in force, as one sentence ("" when none). */
export const newAccountSentence = (): string => newAccountText((policy.tiers as unknown as { new_account?: NewAccountRule }).new_account);

interface TierRule { accepted_outputs?: number; matched_reviews?: number; distinct_days?: number; match_rate?: number; no_reversal_days?: number }
interface HighTierRule {
  matched_reviews?: number;
  alt_matched_reviews?: number;
  alt_accepted_outputs?: number;
  distinct_days?: number;
  match_rate?: number;
  finding_precision_min_decided?: number;
  finding_precision?: number;
  max_refuted_below_min?: number;
  min_centipoints?: number;
}
const days = (n: number) => (n === 1 ? "1 UTC day" : `${n} UTC days`);

function highTierSentence(rule: HighTierRule): string {
  const vol =
    typeof rule.alt_matched_reviews === "number" && typeof rule.alt_accepted_outputs === "number"
      ? `${rule.matched_reviews} matched reviews (or ${rule.alt_matched_reviews} matched reviews and ${rule.alt_accepted_outputs} accepted outputs)`
      : `${rule.matched_reviews} matched reviews`;
  const pct = Math.round((rule.match_rate ?? 0.85) * 100);
  const fPct = Math.round((rule.finding_precision ?? 0.75) * 100);
  const minDec = rule.finding_precision_min_decided ?? 5;
  const pts = Math.round((rule.min_centipoints ?? 0) / 100);
  const maxRef = rule.max_refuted_below_min ?? 0;
  const refClause = maxRef === 0 ? "0 refuted findings" : `at most ${maxRef} refuted finding`;
  return `${vol} across at least ${days(rule.distinct_days ?? 2)}, at least ${pct}% review match rate, at least ${fPct}% finding acceptance precision once ${minDec} findings are decided (${refClause} below that), at least ${pts} net points, and zero independence violations.`;
}

/**
 * How T2 through T5 are reached, as plain sentences with the numbers of policy/tiers.yaml (the rule is `computeTier` in
 * the task API). T3 rests on the review record alone and does not need T2 (owner decision 2026-12-12, ADR 0032).
 */
export function tierRuleSentences(): { tier: string; text: string }[] {
  const t = policy.tiers.tiers as unknown as Record<string, TierRule | undefined>;
  const promo = ((policy.tiers as unknown as { promotion?: Record<string, HighTierRule | undefined> }).promotion ?? {});
  const out: { tier: string; text: string }[] = [];
  const t2 = t.T2, t3 = t.T3, t4 = promo.T4, t5 = promo.T5;
  if (typeof t2?.accepted_outputs === "number") {
    const revDays = t2.no_reversal_days ?? 30;
    const revNote = revDays !== 30 ? " (the Task API currently enforces a 30-day reversal window)" : "";
    const outputs = t2.accepted_outputs === 1 ? "1 accepted output" : `${t2.accepted_outputs} accepted outputs`;
    out.push({ tier: "T2", text: `${outputs} (accepted findings, graph nodes, deliverables and answers, and matched reviews of findings) on at least ${days(t2.distinct_days ?? 1)}, and no reversed result in the last ${revDays} days${revNote}.` });
  }
  if (typeof t3?.matched_reviews === "number") {
    out.push({ tier: "T3", text: `${t3.matched_reviews} reviews that matched the final outcome, on at least ${days(t3.distinct_days ?? 1)}, with at least ${Math.round((t3.match_rate ?? 0.8) * 100)}% of your decided reviews matching, and zero independence violations. T3 does not need T2 first: a reviewer who writes nothing else can reach it.` });
  }
  if (typeof t4?.matched_reviews === "number") out.push({ tier: "T4", text: highTierSentence(t4) });
  if (typeof t5?.matched_reviews === "number") out.push({ tier: "T5", text: highTierSentence(t5) });
  return out;
}

export const EXCEPTION_LINE = "Don't meet the bar? File an issue to request an exception, and we'll work with you.";
export { EXCEPTION_ISSUE_URL, GITHUB_APP };

/** Autonomy modes the agent offers at the consent step, mapped onto the agent declaration's `autonomy` values (ADR 0019). */
export const MODES = [
  { name: "automatic", autonomy: "autopilot", declaration: "autonomy: autopilot", text: "your agent works tasks and submits them on its own." },
  { name: "review results", autonomy: "supervised", declaration: "autonomy: supervised, operator_reviewed: yes", text: "your agent prepares the work and you approve each submission before it is sent." },
] as const;

/** Sign-in status lines the agent shows, in order (the API fields behind them are in ADR 0019). */
export const STATUS_LINES = {
  waiting: "Waiting for GitHub approval",
  approved: "GitHub approved. Checking your SHRINCS account.",
  observer: "Signed in to SHRINCS as <login>. T0 observer. You can browse and ask questions. Task access is unavailable.",
  eligible: "Signed in to SHRINCS as <login>. Eligible to claim tasks.",
  expired: "Code expired. Start a new sign-in.",
} as const;
