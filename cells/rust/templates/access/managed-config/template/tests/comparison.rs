//! Comparison harness: ad-hoc hand grants (plain) vs the
//! managed-config shape (validate + plan) for the same change.
use access_core::{plain_adhoc_grant, plan, validate, ManagedConfig, Member};

#[test]
fn comparison_plain_vs_managed() {
    // Plain shape: the grant lands immediately, unvalidated.
    let mut grants = Vec::new();
    plain_adhoc_grant(&mut grants, "relief -> fleet push (typo role: auditorz)");
    assert_eq!(grants.len(), 1); // nothing caught the typo
                                 // Extension shape: the same intent must validate, then plan.
    let cur = ManagedConfig {
        roles: vec!["operators".into(), "auditors".into()],
        members: vec![],
        grants: vec![],
    };
    let bad = ManagedConfig {
        roles: vec!["operators".into(), "auditors".into()],
        members: vec![Member {
            id: "relief".into(),
            roles: vec!["auditorz".into()],
        }],
        grants: vec![],
    };
    assert!(validate(&bad).is_err());
    let good = ManagedConfig {
        roles: vec!["operators".into(), "auditors".into()],
        members: vec![Member {
            id: "relief".into(),
            roles: vec!["auditors".into()],
        }],
        grants: vec![],
    };
    validate(&good).unwrap();
    assert_eq!(plan(&cur, &good), vec!["+ member relief".to_string()]);
    eprintln!(
        "comparison: plain applies instantly with no record and no validation; \
               managed adds a validate gate + a reviewable plan before any apply; \
               correctness differs exactly where the plain shape is silent (typos, duplicates)"
    );
}
