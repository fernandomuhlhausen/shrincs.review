//! Ranking while the clock goes on: the traces hold one time per step.
mod common;
use common::{Env, NOW};
use shrincs_api::{context::{App, Host}, db::{Db, params}, js::iso, leases::{Capability, rank_candidates}, people::person_row};
use std::sync::{Arc, atomic::{AtomicI64, Ordering}};

/// A millisecond later at each look.
struct Ticking(Arc<AtomicI64>);
impl Host for Ticking {
    fn now(&self) -> i64 { self.0.fetch_add(1, Ordering::SeqCst) }
    fn random(&self) -> f64 { 0.0 }
    fn random_bytes(&self, n: usize) -> Vec<u8> { vec![0; n] }
}

/// Reviews that are alike and become starved while the candidates are ranked: all of them are starved or none is.
#[test]
fn one_time_for_all_candidates() {
    let env = Env::new();
    let clock = Arc::new(AtomicI64::new(NOW));
    let app = Arc::new(App::new(
        Box::new(Ticking(clock.clone())), Box::new(common::Nobody), Box::new(shrincs_api::context::DiskLoader), Default::default(), Default::default(), Default::default(), env.app.content.read().clone(),
    ));
    let db = Db::hold(&env.db);
    db.run("INSERT INTO people (id, login, created_at, tier, updated_at) VALUES (77, 'u77', '2020-01-01T00:00:00.000Z', 'T2', ?1)", [iso(NOW)]).unwrap();
    for n in 0..40 {
        db.run("INSERT INTO tasks (id, kind, title, scope, skill_track, min_tier, slots, points_basis, base_state, synthetic, subject, subject_round, available_at, imported_at)
            VALUES (?1, 'object-review', 'Review', 's', 'general', 'T1', 3, '100', 'open', 1, ?2, 1, ?3, ?3)", params![format!("TASK-9500{n:02}"), format!("COD-x{n:02}"), iso(NOW - 24 * 3_600_000)]).unwrap();
    }
    drop(db);
    let hours = app.content.read().policy.num(&["dispatch", "review_starvation_hours"]).unwrap();
    let (mut starved, mut not) = (0, 0);
    for k in 0..120 {
        clock.store(NOW, Ordering::SeqCst);
        Db::hold(&env.db).run("UPDATE tasks SET available_at = ? WHERE subject LIKE 'COD-x%'", [iso(NOW + k - (hours * 3_600_000.0) as i64)]).unwrap();
        let ctx = app.ctx(Db::hold(&env.db));
        let person = person_row(&ctx, 77).unwrap().unwrap();
        let ranked = rank_candidates(&ctx, &person, &Capability::default(), &[], None, false).unwrap().eligible;
        let mine: Vec<(String, u8)> = ranked.iter().filter(|c| c.t.subject.as_ref().is_some_and(|s| s.starts_with("COD-x"))).map(|c| (c.t.id.clone(), c.class)).collect();
        assert_eq!(mine.len(), 40);
        assert!(mine.is_sorted_by(|a, b| a.0 < b.0) && mine.iter().all(|m| m.1 == mine[0].1), "{k} ms: {mine:?}");
        if mine[0].1 == 2 { starved += 1 } else { not += 1 }
    }
    assert!(starved > 0 && not > 0, "the threshold was crossed: {starved} {not}");
}
