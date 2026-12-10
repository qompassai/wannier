# Snippets — managed-config

Each snippet is a file under `docs/snippets/`; the gate
compiles every file with `rustc` (edition 2021).

## Config-as-data validation

```rust
// Snippet: config-as-data — members name roles, roles are the
// only grant vocabulary, and validation runs before any apply.
fn main() {
    let roles = ["operators", "auditors"];
    let member_roles = ["operators"];
    assert!(member_roles.iter().all(|r| roles.contains(r)));
    println!("roles resolve against the declared set");
}
```

## Plan is a pure diff

```rust
// Snippet: the plan is a pure diff. Applying it is a separate
// reviewed act — the template never applies silently.
fn plan(add: &[&str], remove: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = add.iter().map(|a| format!("+ {a}")).collect();
    v.extend(remove.iter().map(|r| format!("- {r}")));
    v
}
fn main() { assert_eq!(plan(&["member relief"], &[]), vec!["+ member relief".to_string()]); }
```
