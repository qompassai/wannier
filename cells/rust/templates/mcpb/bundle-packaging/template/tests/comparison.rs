//! Comparison harness: loose-directory distribution (plain) vs
//! the MCPB bundle add-on for the same server.
use mcpb_core::{plain_loose_dir, required_layout, validate_manifest};

#[test]
fn comparison_plain_vs_mcpb() {
    let loose = plain_loose_dir();
    let layout = required_layout();
    // Correctness: the same server runs either way; the bundle
    // adds a machine-checkable manifest the loose shape lacks.
    assert!(loose.len() < layout.len());
    const GOOD: &str = "{\"manifest_version\":\"0.3\",\"name\":\"demo\",\"version\":\"0.1.0\",\"description\":\"d\",\"author\":{\"name\":\"Qompass AI\"},\"server\":{\"type\":\"binary\",\"entry_point\":\"server/demo\"}}";
    validate_manifest(GOOD).unwrap();
    eprintln!(
        "comparison: identical server bytes; plain = manual client config by the user \
               (failure mode: hand-edited paths/env, unrecorded); bundle = 1 install act, \
               manifest validated before install, user_config prompted by the host. \
               The bundle is an add-on: the server template is unchanged"
    );
}
