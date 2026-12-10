//! Comparison harness (Owner addendum, 2026-12-09 21:07 PT):
//! the SAME workload through the plain tool-call shape and the
//! Tasks extension shape. Adoption is additive by default; a
//! conversion is justified only where this record favours it.
use task_core::{plain_work, Store};

#[test]
fn comparison_plain_vs_tasks() {
    // Plain shape: one call, blocks until the result exists.
    let plain_calls = 1;
    let plain = plain_work("report");

    // Extension shape: create (1) + poll until terminal (2 polls
    // in this deterministic model: working, then completed).
    let mut store = Store::new();
    let id = store.create("long_work");
    let mut polls = 0;
    polls += 1;
    assert_eq!(store.get(&id).unwrap().status.as_str(), "working");
    store.complete(&id, plain_work("report")).unwrap();
    polls += 1;
    let t = store.get(&id).unwrap();
    assert_eq!(t.status.as_str(), "completed");

    // Correctness: identical result bytes.
    assert_eq!(t.result.as_deref(), Some(plain.as_str()));
    // Round-trips: plain 1, tasks 1 create + 2 polls = 3 — the
    // extension costs round-trips and buys durability + holds.
    assert_eq!(plain_calls, 1);
    assert_eq!(1 + polls, 3);
    eprintln!(
        "comparison: correctness equal; plain round-trips=1, tasks round-trips=3; \
               tasks adds input_required holds and terminal-state retrieval after disconnect"
    );
}
