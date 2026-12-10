//! Comparison harness: plain whole-state read vs Events poll.
use events_core::{plain_latest, Log};

#[test]
fn comparison_plain_vs_events_poll() {
    let mut log = Log::new();
    for i in 0..5 {
        log.append("verdict.landed", 100 + i, "v");
    }
    // Plain shape: every check transfers/reads the full state.
    let latest = plain_latest(&log, "verdict.landed").unwrap();
    assert_eq!(latest.id, 5);
    // Extension shape: poll from cursor 3 returns only 4,5.
    let page = log.poll("verdict.landed", 3, 10);
    assert_eq!(page.events.len(), 2);
    assert_eq!(page.cursor, 5);
    // Correctness: the poll tail's last event IS the plain latest.
    assert_eq!(page.events.last().unwrap(), &latest);
    eprintln!(
        "comparison: same terminal state; plain re-reads everything per check, \
               poll transfers only the delta and reports truncated gaps; \
               push/webhook are not offered (SSRF-shaped, Owner ruling)"
    );
}
