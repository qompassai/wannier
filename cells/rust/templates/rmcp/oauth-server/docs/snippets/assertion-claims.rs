// Snippet: the assertion's claims discipline — iss == sub ==
// client id, aud is the AS issuer identifier ONLY (never the
// token endpoint URL), lifetime <= 300 s, jti single-use.
fn main() {
    let (iss, sub, aud) = ("client-1", "client-1", "https://as.example.invalid");
    assert_eq!(iss, sub);
    assert!(!aud.ends_with("/token"));
    println!("assertion claims pinned: iss==sub, aud=issuer");
}
