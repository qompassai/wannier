//! OAuth Client Credentials (`io.modelcontextprotocol/oauth-client-credentials`,
//! Stable; ext-auth @ 7b5b697, MIT — spec facts re-derived, no
//! text or code taken) — JWT-assertion shape ONLY (RFC 7523
//! `private_key_jwt`). There is NO client-secret code path in
//! this template: a secret presentation is refused, not handled.
//! Estate reference: `oauth-cc-adoption-20261209` (hybrid
//! Ed25519 + ML-DSA-65 profile, standalone AS, 300 s tokens).
use std::collections::HashSet;

pub const EXT_ID: &str = "io.modelcontextprotocol/oauth-client-credentials";
pub const MAX_ASSERTION_S: u64 = 300;
pub const TOKEN_TTL_S: u64 = 300;

#[derive(Clone, Debug)]
pub struct Claims {
    pub iss: String,
    pub sub: String,
    pub aud: String,
    pub iat: u64,
    pub exp: u64,
    pub jti: String,
    pub scope: String,
}

pub struct Validator {
    pub issuer: String,
    seen_jti: HashSet<String>,
}

impl Validator {
    pub fn new(issuer: &str) -> Self {
        Validator {
            issuer: issuer.to_string(),
            seen_jti: HashSet::new(),
        }
    }

    /// Client acquisition side + server validation side meet
    /// here: the AS validates the assertion, then mints a
    /// short-lived access token. Signature verification is
    /// injected (`verify`) — the estate profile verifies BOTH
    /// hybrid signatures; this template never weakens it to one.
    pub fn token_from_assertion(
        &mut self,
        auth_method: &str,
        claims: &Claims,
        now: u64,
        verify: &dyn Fn(&Claims) -> bool,
    ) -> Result<String, String> {
        if auth_method != "private_key_jwt" {
            // Covers client_secret_basic / client_secret_post:
            // the method does not exist here, by design.
            return Err("invalid_client".to_string());
        }
        if claims.iss != claims.sub {
            return Err("invalid_grant".to_string());
        }
        if claims.aud != self.issuer {
            return Err("invalid_grant".to_string());
        }
        if claims.exp <= now || claims.exp - claims.iat > MAX_ASSERTION_S {
            return Err("invalid_grant".to_string());
        }
        if !self.seen_jti.insert(claims.jti.clone()) {
            return Err("invalid_grant".to_string());
        }
        if !verify(claims) {
            return Err("invalid_client".to_string());
        }
        Ok(format!(
            "at+jwt:{}:{}:{}",
            claims.sub,
            claims.scope,
            now + TOKEN_TTL_S
        ))
    }

    /// Resource-server side: per-request bearer validation —
    /// audience, expiry, and scope are all checked per request.
    pub fn validate_access(
        &self,
        token_aud: &str,
        token_exp: u64,
        token_scope: &str,
        required_scope: &str,
        now: u64,
    ) -> Result<(), u16> {
        if token_exp <= now {
            return Err(401);
        }
        if token_aud != self.issuer {
            return Err(401);
        }
        if !token_scope.split(' ').any(|s| s == required_scope) {
            return Err(403);
        }
        Ok(())
    }
}

/// Plain shape: today's estate default — a local stdio server
/// reached over SSH/Tailscale, where the transport IS the trust
/// boundary and no token exists at all.
pub fn plain_local_call(tool: &str) -> String {
    format!("ok:{tool} (local trust, no token)")
}

pub fn describe() -> String {
    format!("{{\"name\":\"oauth-server\",\"extension\":\"{EXT_ID}\",\"tokenEndpointAuthMethods\":[\"private_key_jwt\"]}}")
}

pub fn handle_line(line: &str) -> Option<String> {
    if line.contains("\"ping\"") {
        return Some("{\"jsonrpc\":\"2.0\",\"result\":{}}".to_string());
    }
    if line.contains("server/discover") {
        return Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"result\":{{\"extensions\":{{\"{EXT_ID}\":{{}}}}}}}}"
        ));
    }
    Some(
        "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32601,\"message\":\"method not found\"}}"
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn claims() -> Claims {
        Claims {
            iss: "client-1".into(),
            sub: "client-1".into(),
            aud: "https://as.example.invalid".into(),
            iat: 1000,
            exp: 1120,
            jti: "j-1".into(),
            scope: "mcp:invoke".into(),
        }
    }
    fn v() -> Validator {
        Validator::new("https://as.example.invalid")
    }
    // validation half
    #[test]
    fn valid_assertion_mints_token_and_access_validates() {
        let mut val = v();
        let tok = val
            .token_from_assertion("private_key_jwt", &claims(), 1000, &|_| true)
            .unwrap();
        assert!(tok.starts_with("at+jwt:client-1:mcp:invoke"));
        val.validate_access(
            "https://as.example.invalid",
            1300,
            "mcp:invoke",
            "mcp:invoke",
            1100,
        )
        .unwrap();
    }
    // adversarial half
    #[test]
    fn client_secret_presentation_refused() {
        let mut val = v();
        assert_eq!(
            val.token_from_assertion("client_secret_basic", &claims(), 1000, &|_| true),
            Err("invalid_client".to_string())
        );
    }
    #[test]
    fn replayed_assertion_refused() {
        let mut val = v();
        assert!(val
            .token_from_assertion("private_key_jwt", &claims(), 1000, &|_| true)
            .is_ok());
        assert!(val
            .token_from_assertion("private_key_jwt", &claims(), 1000, &|_| true)
            .is_err());
    }
    #[test]
    fn wrong_audience_and_expired_refused() {
        let mut val = v();
        let mut c = claims();
        c.aud = "https://other.invalid".into();
        assert!(val
            .token_from_assertion("private_key_jwt", &c, 1000, &|_| true)
            .is_err());
        let mut val2 = v();
        assert!(val2
            .token_from_assertion("private_key_jwt", &claims(), 5000, &|_| true)
            .is_err());
    }
    #[test]
    fn insufficient_scope_is_403_not_401() {
        let val = v();
        assert_eq!(
            val.validate_access(
                "https://as.example.invalid",
                1300,
                "mcp:read",
                "mcp:invoke",
                1100
            ),
            Err(403)
        );
    }
}
