# Snippets — oauth-server

Each snippet is a file under `docs/snippets/`; the gate
compiles every file with `rustc` (edition 2021).

## Assertion claims discipline

```rust
// Snippet: the assertion's claims discipline — iss == sub ==
// client id, aud is the AS issuer identifier ONLY (never the
// token endpoint URL), lifetime <= 300 s, jti single-use.
fn main() {
    let (iss, sub, aud) = ("client-1", "client-1", "https://as.example.invalid");
    assert_eq!(iss, sub);
    assert!(!aud.ends_with("/token"));
    println!("assertion claims pinned: iss==sub, aud=issuer");
}
```

## No client-secret path

```rust
// Snippet: there is no client-secret path. A secret
// presentation is a refusal, not a fallback branch.
fn authenticate(method: &str) -> Result<(), String> {
    if method != "private_key_jwt" { return Err("invalid_client".into()); }
    Ok(())
}
fn main() { assert!(authenticate("client_secret_basic").is_err()); println!("secret refused"); }
```
