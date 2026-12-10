// Snippet: poll with a cursor — stateless, at-least-once.
// The client deduplicates on eventId; a truncated page means
// the gap is unrecoverable and must be surfaced, not hidden.
fn main() {
    let (cursor, truncated) = (41u64, false);
    println!("resume from cursor {cursor}; truncated={truncated}");
}
