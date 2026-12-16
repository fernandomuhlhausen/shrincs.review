//! Direct calls of api/src/mcp/corpus.ts.
use super::{Call, map, set};
use serde_json::{Value, json};
use shrincs_api::{checker::{follow_ups::DerivedLead, knowledge_web::{KnowledgeAtlas, LiveRecordFact}, pins::IndexedPin}, mcp::corpus::{Corpus, Live, corpus}, util::{Object, Res}};

fn atlas(a: &KnowledgeAtlas) -> Value {
    /// The fields in the order in which TypeScript writes them for this kind, without those that have no value.
    fn record(r: &LiveRecordFact) -> Value {
        let mut all = json!(r);
        if r.kind != "graveyard" {
            all.as_object_mut().unwrap().shift_remove("boundary_tested");
        }
        // An absent `pins` is undefined for a ticket and an empty list for a curated node.
        if let Some(p) = &r.pinned && let Some(pins) = p.get("pins").cloned().or_else(|| (r.evidence_summary.is_none()).then(|| json!([]))) {
            all["pin_refs"] = pins;
        }
        let sources = ["evidence_summary", "pin_refs", "baseline"];
        let mut keys = vec!["id", "kind", "path", "finding_type", "stratum", "sublayer", "sha256", "state", "severity", "amnesty_promoted_to", "misalignment_origin", "reproduction"];
        if r.evidence_summary.is_some() {
            keys.extend(sources);
        }
        keys.extend(["parent_task", "pin_hint", "pin_paths"]);
        if r.evidence_summary.is_none() {
            keys.extend(sources);
        }
        keys.extend(["boundary_truncated_fields", "targets", "title", "summary", "assumptions", "boundary_tested", "authors", "created"]);
        keys.into_iter().filter_map(|k| Some((k.to_owned(), all.get(k)?.clone()))).collect::<Object>().into()
    }
    let pin = |p: &IndexedPin| {
        let paths = p.paths().cloned().unwrap_or_default();
        let same: Object = p.same_commit_paths.iter().map(|(k, v)| (k.clone(), v.as_str().into())).collect();
        let dirs: Vec<String> = paths.keys().filter(|k| k.ends_with('/')).cloned().collect();
        json!({ "data": p.data, "paths": paths, "sameCommitPaths": same, "hasPaths": !paths.is_empty() || !same.is_empty(), "dirKeys": dirs })
    };
    // The index has no order of its own: that of the pin records.
    let pins = a.records.keys().filter_map(|id| Some((id, pin(a.pins.get(id)?))));
    json!({
        "baseline": a.baseline, "pins": map(pins), "strataPolicy": a.policy.at(&["strata"]), "strata": a.strata, "records": map(a.records.iter().map(|(id, r)| (id, record(r)))), "curatedNodeIds": set(&a.curated_node_ids),
        "curatedNeighbors": map(&a.curated_neighbors), "topics": map(&a.topics), "topicsByTarget": map(&a.topics_by_target), "webFreshness": map(&a.web_freshness),
        "edgesOut": map(&a.edges_out), "edgesIn": map(&a.edges_in),
    })
}

fn entry(c: &Corpus, e: Live) -> Res<Value> {
    Ok(json!({
        "type": e.typ, "path": e.path, "baseline": e.baseline, "state": e.state, "severity": e.severity, "created": e.created, "updated": e.updated, "authors": e.authors, "targets": e.targets,
        "links": e.links().collect::<Vec<_>>(), "pins": e.pins().collect::<Vec<_>>(), "trusted": e.trusted, "facts": c.facts(&e)?, "id": e.id, "kind": e.kind,
        "text": e.texts().map(|(k, v)| (k.to_owned(), v.into())).collect::<Object>(),
    }))
}

fn follow_up(f: &DerivedLead) -> Value {
    json!({
        "id": f.id, "derived": true, "source": f.source, "source_path": f.source_path, "index": f.index, "title": f.title, "question": f.question, "why": f.why, "targets": f.targets,
        "severity_guess": f.severity_guess, "suggested_kind": f.suggested_kind, "credited": f.credited, "agent": f.agent, "created": f.created, "state": f.state, "promoted_to": f.promoted_to,
    })
}

fn whole(c: &Corpus) -> Res<Value> {
    let entries = c.entries().map(|e| Ok((e.id.clone(), entry(c, e)?))).collect::<Res<Vec<_>>>()?;
    let versions: Object = c.baselines().iter().filter_map(|b| Some((b.clone(), c.spec_versions(b)?.clone()))).collect();
    Ok(json!({
        "entries": map(entries), "incoming": map(c.incoming().map(|(id, from)| (id, set(from)))), "outcomes": map(&c.outcomes), "followUps": c.follow_ups().iter().map(follow_up).collect::<Vec<_>>(),
        "atlas": atlas(&c.atlas), "baselineCurrent": c.baseline_current, "baselines": c.baselines(), "specVersions": versions, "lastUpdated": c.last_updated(), "builtAt": c.built_at,
    }))
}

pub const CALLS: &[Call] = &[("mcp/corpus.corpus", |ctx, _| whole(&*corpus(ctx)?))];
