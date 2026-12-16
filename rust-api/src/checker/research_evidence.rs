//! Descriptive projections of merged evidence. Nothing here grants acceptance, changes credit or executes attachments.
//! Mirrors checker/src/research-evidence.ts.
use super::{
    derive::{DeriveContext, FindingOutcome, NodeAssessment, by_subject, derive_node_assessment, is_amnesty_promoted_graveyard, review_round},
    model::{EVIDENCE_METHODS, FindingBundle, RecordFile, RepoContent}, schema::GRAVEYARD_REASONS, text::locale_cmp,
};
use crate::{js, util::Res};
use serde::Serialize;
use serde_json::Value;
use std::{collections::{HashMap, HashSet}, sync::Arc};

#[derive(Clone, Debug, Serialize)]
pub struct NarrowerClaim {
    pub review_id: String,
    /// Reviewer text. Envelope before sending to an agent.
    pub claim: String,
}

/// An absent field is left out. The order of the fields is that of the JSON.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ResearchEvidence {
    /// "accepted" | "pending" | "closed" | "reported" | "verified" | "disputed" | "superseded"
    pub group: &'static str,
    /// `NodeAssessment::basis`.
    pub basis: &'static str,
    pub counted_reviews: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conflicting_verdicts: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub narrower_claims: Option<Vec<NarrowerClaim>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reproduction: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub historical_reproductions: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_reproductions: Option<usize>,
    /// Methods declared by current counted reviewers. Never inferred from prose, file names or links.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methods: Option<Vec<&'static str>>,
}

/// Current scope and reproducibility are distinct from a finding's disposition.
pub fn finding_evidence(bundle: &FindingBundle, outcome: Option<&FindingOutcome>) -> ResearchEvidence {
    let state = outcome.map_or(if bundle.withdrawal.is_some() { "withdrawn" } else { "in-review" }, |o| &o.state);
    let group = match state {
        "accepted" => "accepted",
        "intake-rejected" | "refuted" | "duplicate" | "withdrawn" | "rescoped" | "redacted" => "closed",
        _ => "pending",
    };
    let counted: HashSet<&str> = outcome.iter().flat_map(|o| &o.reviews).filter(|r| r.counted).map(|r| r.id.as_str()).collect();
    let basis = if outcome.and_then(|o| o.decided_by.as_deref()).is_some_and(|d| !d.is_empty()) {
        "maintainer"
    } else if outcome.and_then(|o| o.designation.as_ref()).is_some_and(|d| js::truthy(d.get("applied"))) {
        "designation"
    } else if group != "pending" && state != "withdrawn" && !counted.is_empty() {
        "reviews"
    } else {
        "none"
    };
    let base = ResearchEvidence { group, basis, counted_reviews: counted.len(), ..Default::default() };
    if state == "redacted" {
        return base;
    }
    let round = outcome.map_or_else(|| review_round(&bundle.finding), |o| o.review_round);
    let (mut narrowed, mut methods, mut attempts) = (vec![], HashSet::new(), HashSet::new());
    let (mut historical, mut excluded) = (0, 0);
    for r in bundle.reviews.iter().filter(|r| r.str("subject") == Some(bundle.finding.id())) {
        let reproduced = usize::from(r.str("reproduction") == Some("reproduced"));
        if review_round(r) < round {
            historical += reproduced;
            continue;
        }
        if !counted.contains(r.id()) {
            excluded += reproduced;
            continue;
        }
        attempts.insert(r.str("reproduction"));
        methods.extend(r.get("evidence_receipts").and_then(Value::as_array).into_iter().flatten().filter_map(|x| x.get("method")?.as_str()));
        if let Some(claim) = r.str("narrower_claim").filter(|c| r.str("verdict") == Some("valid-narrower") && !js::trim(c).is_empty()) {
            narrowed.push(NarrowerClaim { review_id: r.id().to_owned(), claim: claim.to_owned() });
        }
    }
    narrowed.sort_by(|a, b| locale_cmp(&a.review_id, &b.review_id));
    let (yes, no) = (attempts.contains(&Some("reproduced")), attempts.contains(&Some("not-reproduced")));
    // Full and narrower support both support the finding. Preserve the narrower text separately.
    let positions = outcome.map_or(0, |o| usize::from(o.support > 0) + usize::from(o.refute > 0) + o.duplicate.len());
    ResearchEvidence {
        conflicting_verdicts: Some(positions > 1), narrower_claims: Some(narrowed),
        reproduction: Some(match (yes, no) {
            (true, true) => "mixed",
            (true, false) => "reproduced",
            (false, true) => "not-reproduced",
            _ if attempts.len() == 1 && attempts.contains(&Some("not-applicable")) => "not-applicable",
            _ => "not-attempted",
        }),
        historical_reproductions: Some(historical), excluded_reproductions: Some(excluded), methods: Some(EVIDENCE_METHODS.into_iter().filter(|m| methods.contains(m)).collect()), ..base
    }
}

/// `graveyardEvidenceForRepo(repo, ctx)`. Index once per snapshot. Never infer independent support from a merged file or
/// missing policy context.
pub struct GraveyardEvidence<'a> {
    dctx: Option<&'a DeriveContext>,
    /// What `derive_all` found with the same context: the same assessment for every record that no other one supersedes.
    known: Option<&'a HashMap<String, NodeAssessment>>,
    reviews: HashMap<&'a str, Vec<Arc<RecordFile>>>,
    decisions: HashMap<&'a str, Vec<Arc<RecordFile>>>,
}

impl<'a> GraveyardEvidence<'a> {
    pub fn of(repo: &'a RepoContent, dctx: Option<&'a DeriveContext>, known: Option<&'a HashMap<String, NodeAssessment>>) -> GraveyardEvidence<'a> {
        let index = known.is_none() && dctx.is_some();
        GraveyardEvidence { dctx, known, reviews: if index { by_subject(&repo.reviews) } else { HashMap::new() }, decisions: if index { by_subject(&repo.decisions) } else { HashMap::new() } }
    }

    pub fn evidence(&self, g: &RecordFile, status: Option<&str>) -> Res<ResearchEvidence> {
        let reason = g.str("reason_code").and_then(|r| GRAVEYARD_REASONS.iter().copied().find(|x| *x == r)).unwrap_or("other");
        if status == Some("deprecated") || js::truthy(g.get("deprecated")) || is_amnesty_promoted_graveyard(g) {
            return Ok(ResearchEvidence { group: "superseded", basis: "none", reason_code: Some(reason), ..Default::default() });
        }
        let assessment = match (self.known, self.dctx) {
            (Some(known), _) => known.get(g.id()).copied(),
            (None, Some(dctx)) => {
                let of = |m: &HashMap<&str, Vec<Arc<RecordFile>>>| m.get(g.id()).cloned().unwrap_or_default();
                Some(derive_node_assessment(g, &of(&self.reviews), dctx, &[], &of(&self.decisions))?)
            }
            (None, None) => None,
        };
        let state = status.or(assessment.map(|a| a.status));
        let basis = assessment.filter(|a| Some(a.status) == state).map_or("none", |a| a.basis);
        let disputed = assessment.is_some_and(|a| a.disputed);
        // An accepted record describing a blocked or abandoned attempt says nothing about whether a claim held.
        let accepted = state == Some("accepted");
        let supported = accepted && !matches!(basis, "none" | "merge") && g.str("kind") == Some("null-result") && reason == "claim-survived";
        Ok(ResearchEvidence {
            group: if state == Some("rejected") || (!accepted && disputed) { "disputed" } else if supported { "verified" } else { "reported" },
            basis, counted_reviews: assessment.map_or(0, |a| a.counted_reviews), reason_code: Some(reason), conflicting_verdicts: (accepted && disputed).then_some(true), ..Default::default()
        })
    }
}
