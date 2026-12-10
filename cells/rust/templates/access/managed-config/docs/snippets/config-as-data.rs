// Snippet: config-as-data — members name roles, roles are the
// only grant vocabulary, and validation runs before any apply.
fn main() {
    let roles = ["operators", "auditors"];
    let member_roles = ["operators"];
    assert!(member_roles.iter().all(|r| roles.contains(r)));
    println!("roles resolve against the declared set");
}
