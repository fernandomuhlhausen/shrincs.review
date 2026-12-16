import { FINDING_STATES, FINDING_TYPES, SEVERITIES } from "@shrincs/checker";
import { findings, personKey, subjectsOfFinding, type FindingRow } from "./data.ts";
import { SUBJECTS, SUBJECT_KEYS, type SubjectKey } from "./subject.ts";
import { facetCounts, type FacetCount } from "./work.ts";

// Severities are listed worst first (critical ... informational), the order a reader scans them in.
const WORST_FIRST: string[] = [...SEVERITIES].reverse();
const TARGET_VALUES: string[] = [...new Set(findings.flatMap((f) => f.targets))].sort();
const FINDER_VALUES: string[] = [...new Set(findings.map((f) => f.authors[0]).filter((x): x is number => x !== undefined).map(personKey))].sort();
const LIAR_VALUES: string[] = [...new Set(findings.map((f) => f.misalignment_origin?.liar_company).filter((x): x is string => Boolean(x)))].sort();

// `display` gives a value its reader-facing words where the stored value is a key.
interface Facet { label: string; values: () => string[]; match: (f: FindingRow, v: string) => boolean; display?: (v: string) => string }

export const FACETS = {
  about: {
    label: "About",
    values: () => [...SUBJECT_KEYS] as string[],
    match: (f: FindingRow, v: string) => (subjectsOfFinding(f) as string[]).includes(v),
    display: (v: string) => SUBJECTS[v as SubjectKey]?.label ?? v,
  },
  type: { label: "Type", values: () => [...FINDING_TYPES] as string[], match: (f: FindingRow, v: string) => f.finding_type === v },
  state: { label: "State", values: () => [...FINDING_STATES] as string[], match: (f: FindingRow, v: string) => f.state === v },
  claimed: { label: "Claimed severity", values: () => WORST_FIRST, match: (f: FindingRow, v: string) => f.claimed === v },
  verified: {
    label: "Verified severity",
    values: () => [...WORST_FIRST, "unverified"],
    match: (f: FindingRow, v: string) => (v === "unverified" ? f.verified === null : f.verified === v),
  },
  target: {
    label: "Target",
    values: () => TARGET_VALUES,
    match: (f: FindingRow, v: string) => f.targets.includes(v),
  },
  finder: {
    label: "Finder",
    values: () => FINDER_VALUES,
    match: (f: FindingRow, v: string) => f.authors[0] !== undefined && personKey(f.authors[0]) === v,
  },
  origin: {
    label: "Origin",
    values: () => (LIAR_VALUES.length > 0 ? ["misalignment", "direct"] : []),
    match: (f: FindingRow, v: string) => (v === "misalignment" ? Boolean(f.misalignment_origin) : !f.misalignment_origin),
    display: (v: string) => (v === "misalignment" ? "Misalignment (overturned graveyard)" : "Direct finding"),
  },
  liar: {
    label: "Buried by (model company)",
    values: () => LIAR_VALUES,
    match: (f: FindingRow, v: string) => f.misalignment_origin?.liar_company === v,
  },
} as const satisfies Record<string, Facet>;
export type FacetKey = keyof typeof FACETS;

const baseGlobalCounts = new Map<FacetKey, FacetCount[]>();
/** Memoized global facet counts across `findings` so all 500+ facet filter pages share one pass per facet. */
export function globalFacetCounts(k: FacetKey, keep?: string): FacetCount[] {
  let base = baseGlobalCounts.get(k);
  if (!base) {
    base = facetCounts(FACETS[k].values(), findings, FACETS[k].match);
    baseGlobalCounts.set(k, base);
  }
  if (!keep || base.some((c) => c.value === keep)) return base;
  return facetCounts(FACETS[k].values(), findings, FACETS[k].match, keep);
}

/** A facet value in the words a reader sees. */
export function facetValueLabel(k: FacetKey, v: string): string {
  const f: Facet = FACETS[k];
  return f.display ? f.display(v) : v;
}
