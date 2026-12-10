# Snippets — bundle-packaging

Each snippet is a file under `docs/snippets/`; the gate
compiles every file with `rustc` (edition 2021).

## Manifest contract

```rust
// Snippet: the manifest is the bundle's contract — version,
// identity, and the server entry point in one checked document.
fn main() {
    let manifest = "{\"manifest_version\":\"0.3\",\"name\":\"demo\"}";
    assert!(manifest.contains("0.3"));
    println!("manifest shape pinned");
}
```

## Secrets are prompts, not values

```rust
// Snippet: secrets are user_config prompted at install time —
// never values embedded in the bundle.
fn main() {
    let user_config = "{\"api_key\":{\"type\":\"string\",\"sensitive\":true}}";
    assert!(user_config.contains("sensitive"));
    println!("config declares the prompt, not the secret");
}
```
