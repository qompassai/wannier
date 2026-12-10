# Snippets — skills-server

Each snippet is a file under `docs/snippets/`; the gate
compiles every file with `rustc` (edition 2021).

## Manifest entry shape

```rust
// Snippet: a manifest entry pins uri + SHA-256 + size per file;
// the host verifies all three before the skill is used.
// (Digest computation lives in the payload core; shape shown here.)
fn main() {
    let entry = ("skill://demo/SKILL.md", "ba7816bf8f01cfea", 3u64);
    println!("{} {} {} bytes", entry.0, entry.1, entry.2);
}
```

## Approval binds to digest set

```rust
// Snippet: approvals bind to the exact URI+digest set — any
// change revokes the approval; there is no partial trust.
fn approval_valid(bound_digest: &str, current_digest: &str) -> bool { bound_digest == current_digest }
fn main() {
    assert!(approval_valid("abc", "abc"));
    assert!(!approval_valid("abc", "abd"));
    println!("digest change revokes approval");
}
```
