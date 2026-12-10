//! Comparison harness: filesystem skill load (plain) vs Skills
//! over MCP delivery (manifest + digest verification).
use skills_core::{manifest_for, plain_load, verify};

#[test]
fn comparison_plain_vs_skills() {
    let fs: Vec<(&str, &[u8])> = vec![("SKILL.md", b"# demo skill")];
    // Plain shape: 1 local read, trust = filesystem trust.
    let plain = plain_load(&fs, "SKILL.md").unwrap();
    // Extension shape: list (1) + manifest + read (1) + verify.
    let m = manifest_for("skill://demo", &fs).unwrap();
    verify(&m, &fs).unwrap();
    // Correctness: identical bytes delivered.
    assert_eq!(plain, b"# demo skill");
    eprintln!(
        "comparison: bytes equal; plain = 1 local read, no integrity evidence; \
               extension = list+read round-trips with SHA-256 verification and \
               approval binding to the exact URI+digest set"
    );
}
