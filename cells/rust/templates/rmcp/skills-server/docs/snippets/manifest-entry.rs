// Snippet: a manifest entry pins uri + SHA-256 + size per file;
// the host verifies all three before the skill is used.
// (Digest computation lives in the payload core; shape shown here.)
fn main() {
    let entry = ("skill://demo/SKILL.md", "ba7816bf8f01cfea", 3u64);
    println!("{} {} {} bytes", entry.0, entry.1, entry.2);
}
