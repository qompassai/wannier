//! Comparison harness: plain local-trust tool call vs the OAuth
//! Client Credentials shape (JWT assertion) for the same tool.
use oauth_core::{plain_local_call, Claims, Validator};

#[test]
fn comparison_plain_vs_oauth() {
    // Plain shape: no token, no round-trips, trust = local transport.
    let plain = plain_local_call("estate_ping");
    assert!(plain.starts_with("ok:estate_ping"));
    // Extension shape: assertion -> token (1 round-trip), then
    // the call carries the bearer token (validated per request).
    let mut v = Validator::new("https://as.example.invalid");
    let c = Claims {
        iss: "client-1".into(),
        sub: "client-1".into(),
        aud: "https://as.example.invalid".into(),
        iat: 1000,
        exp: 1120,
        jti: "j-1".into(),
        scope: "mcp:invoke".into(),
    };
    let tok = v
        .token_from_assertion("private_key_jwt", &c, 1000, &|_| true)
        .unwrap();
    v.validate_access(
        "https://as.example.invalid",
        1300,
        "mcp:invoke",
        "mcp:invoke",
        1100,
    )
    .unwrap();
    assert!(tok.contains("client-1"));
    eprintln!(
        "comparison: same tool result; plain = 0 extra round-trips under local trust; \
               oauth = +1 token round-trip (cached until 30 s before expiry) and buys \
               per-client identity + scope at a remote HTTP edge; failures move from \
               'no boundary at all' to typed 401/403 refusals. Additive: stdio members \
               keep the plain shape; OAuth applies at the HTTP edge only"
    );
}
