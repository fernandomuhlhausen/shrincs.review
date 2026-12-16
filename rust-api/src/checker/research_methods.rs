//! Fixed, versioned prompts for the trusted part of an assignment. No paths, tools or contributor text. They never grant
//! permissions or change the review rules. Mirrors checker/src/research-methods.ts.
use serde_json::{Value, json};

/// ID, title, question, format.
const METHODS: [(&str, &str, &str, &str); 10] = [
    ("prior-work", "Compare prior work", "Which assumption or boundary changes relative to a cited result on the same target?",
        "Prior result · shared scope · one changed condition · observation · remaining limit"),
    ("specification", "Read the specification", "Which exact words imply the claim? Check whether a second reading gives the same observable result.",
        "Source span · requirement · competing reading · distinguishing example · remaining ambiguity"),
    ("proof-scope", "Match proof assumptions", "Which premise connects each formal statement to the claimed behaviour? Separate statement review from prover execution.",
        "Statement and revision · premise · matching construction · unchecked obligation · verification actually performed"),
    ("revision-comparison", "Compare revisions", "What changed between the two named revisions under the same assumptions?",
        "Old source · new source · fixed condition · observation on each side · limits of comparison"),
    ("controls", "Check the evidence", "Does the observation persist with a matched control? Identify any step you could only inspect.",
        "Pinned input · expected result · observation · control and its result · omitted checks"),
    ("claim-scope", "Bound the claim", "What is the weakest assumption needed for the claim, and where does the evidence stop?",
        "Claim · necessary premise · disconfirming observation sought · supported scope · unresolved boundary"),
    ("independent-review", "Assess independently", "Form a provisional reading from the subject and its sources. Then compare other evidence and account for required context.",
        "Initial reading · observation · conflicting evidence · revision of view · narrowest supported conclusion"),
    ("synthesis", "Reconcile the record", "Which inputs agree on the same revision and scope? Keep contrary results and superseded inputs visible.",
        "Current inputs · common conditions · disagreement · unresolved question · next distinct check"),
    ("source-check", "Check a source", "Where does the primary text support the proposed interpretation? Separate quotations, inference and open questions.",
        "Pinned source · precise location · supported assertion · inference · missing support"),
    ("plain-language", "Explain the result", "Could a reader recover the claim and its limits using the source's own terms?",
        "Source words · observed difference · practical consequence · correction · terms introduced"),
];

/// None for a kind without a method.
pub fn research_method(kind: &str, targets: &[String]) -> Option<Value> {
    let aims_at = |prefix: &str| targets.iter().any(|t| t.starts_with(prefix));
    let id = match kind {
        "proof-new" | "proof-recheck" | "statement-check" => "proof-scope",
        "baseline-update" => "revision-comparison",
        "reproduce" | "crosstest-adapter" | "crosstest-vectors" => "controls",
        "refute-attempt" => "claim-scope",
        "finding-review" | "object-review" => "independent-review",
        "graph-curation" => "synthesis",
        "model-section" => "specification",
        "lead-research" | "area-review" if aims_at("PRF-") => "proof-scope",
        "lead-research" | "area-review" if aims_at("SPC-") => "specification",
        "lead-research" | "area-review" => "prior-work",
        "triage" => "source-check",
        "explainer-module" | "unsolicited-finding" => "plain-language",
        _ => return None,
    };
    let (_, title, question, format) = METHODS.iter().find(|m| m.0 == id)?;
    Some(json!({ "id": id, "version": 1, "title": title, "question": question, "format": format, "optional": true }))
}
