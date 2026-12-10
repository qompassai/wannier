// Snippet: approvals bind to the exact URI+digest set — any
// change revokes the approval; there is no partial trust.
fn approval_valid(bound_digest: &str, current_digest: &str) -> bool { bound_digest == current_digest }
fn main() {
    assert!(approval_valid("abc", "abc"));
    assert!(!approval_valid("abc", "abd"));
    println!("digest change revokes approval");
}
