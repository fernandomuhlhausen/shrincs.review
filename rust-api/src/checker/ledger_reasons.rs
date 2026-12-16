//! Read-only explanations for ledger adjustments (reversals and reconcile-adjust rows). They use the existing `reverses`
//! linkage and the recorded event type only: no current repository content, amounts, settlement or scoring. Mirrors
//! checker/src/ledger-reasons.ts.
use super::points::{RECONCILE_ADJUST_EVENT, is_reversal_event};

/// The reason code and a plain sentence that names the linked original row; None for an ordinary entry.
/// `original`: the event of a row of this ledger view, by its sequence number.
pub fn explain_ledger_entry<'a>(event: &str, reverses: Option<i64>, original: impl Fn(i64) -> Option<&'a str>) -> Option<(&'static str, String)> {
    if !is_reversal_event(event) {
        return None;
    }
    let link = match reverses.map(|seq| (seq, original(seq))) {
        Some((seq, Some(event))) => format!("seq {seq} ({event})"),
        Some((seq, None)) => format!("seq {seq} (not in this ledger view)"),
        None => "no linked entry".to_owned(),
    };
    Some(if event == RECONCILE_ADJUST_EVENT {
        ("repricing", format!("Amount changed while the outcome still stood (repricing); reverses {link}."))
    } else {
        ("other", format!("Reason unknown: the ledger does not record why the outcome stopped standing; reverses {link}."))
    })
}
