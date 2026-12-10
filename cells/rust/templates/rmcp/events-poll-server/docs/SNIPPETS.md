# Snippets — events-poll-server

Each snippet is a file under `docs/snippets/`; the gate
compiles every file with `rustc` (edition 2021).

## Poll with cursor

```rust
// Snippet: poll with a cursor — stateless, at-least-once.
// The client deduplicates on eventId; a truncated page means
// the gap is unrecoverable and must be surfaced, not hidden.
fn main() {
    let (cursor, truncated) = (41u64, false);
    println!("resume from cursor {cursor}; truncated={truncated}");
}
```

## Minimal untrusted payloads

```rust
// Snippet: event payloads are untrusted data. Carry the minimum
// in the payload; fetch detail through tools, never instructions.
fn main() {
    let payload = "{\"eventId\":7,\"name\":\"verdict.landed\"}";
    assert!(!payload.contains("instruction"));
    println!("minimal payload: {payload}");
}
```
