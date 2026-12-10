# Snippets — server-card

Each snippet is a file under `docs/snippets/`; the gate
compiles every file with `rustc` (edition 2021).

## Identity-only card for a stdio member

```rust
// Snippet: a stdio-only member's card carries identity only —
// no `remotes` block is invented for an endpoint that does not exist.
fn main() {
    let card = "{\"name\":\"demo\",\"version\":\"1.0.0\"}";
    assert!(!card.contains("remotes"));
    println!("identity-only card: {card}");
}
```

## Refuse credential material

```rust
// Snippet: cards are public metadata — refuse credential material
// and primitive listings at generation time.
fn validate(card: &str) -> Result<(), String> {
    for banned in ["apiKey", "client_secret", "\"tools\""] {
        if card.contains(banned) { return Err(format!("must not contain {banned}")); }
    }
    Ok(())
}
fn main() { assert!(validate("{\"apiKey\":\"k\"}").is_err()); println!("refusal works"); }
```
