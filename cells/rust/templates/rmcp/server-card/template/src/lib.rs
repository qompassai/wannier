//! Server Card generation (SEP-2127, Beta): a static JSON
//! artefact describing a REMOTE MCP server for pre-connection
//! discovery. Re-derived from the ext-server-card schema shape
//! @ 28db12c (Apache-2.0); field facts only, no code copied.
//! Cards exclude primitives and capabilities by design, and a
//! stdio-only member gets NO invented remote endpoint.
pub const SCHEMA_URL: &str =
    "https://static.modelcontextprotocol.io/schemas/v1/server-card.schema.json";

#[derive(Default)]
pub struct CardInput {
    pub name: String,
    pub version: String,
    pub description: String,
    pub website_url: Option<String>,
    pub repository: Option<String>,
    /// `None` for stdio-only members: the card then carries
    /// identity only and no `remotes` block at all.
    pub remote_url: Option<String>,
    pub protocol_versions: Vec<String>,
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn build_card(i: &CardInput) -> Result<String, String> {
    if i.name.is_empty() || i.version.is_empty() {
        return Err("card requires name and version".to_string());
    }
    let mut out =
        format!(
        "{{\"$schema\":\"{SCHEMA_URL}\",\"name\":\"{}\",\"version\":\"{}\",\"description\":\"{}\"",
        esc(&i.name), esc(&i.version), esc(&i.description));
    if let Some(w) = &i.website_url {
        out += &format!(",\"websiteUrl\":\"{}\"", esc(w));
    }
    if let Some(r) = &i.repository {
        out += &format!(",\"repository\":\"{}\"", esc(r));
    }
    if let Some(u) = &i.remote_url {
        let vers = i
            .protocol_versions
            .iter()
            .map(|v| format!("\"{}\"", esc(v)))
            .collect::<Vec<_>>()
            .join(",");
        out += &format!(",\"remotes\":[{{\"type\":\"streamable-http\",\"url\":\"{}\",\"supportedProtocolVersions\":[{vers}]}}]", esc(u));
    }
    out += "}";
    Ok(out)
}

/// Structural validation the generator runs before emitting:
/// schema URL form, identity present, no primitive listings,
/// no credential material (cards are public metadata).
pub fn validate_card(json: &str) -> Result<(), String> {
    if !json.contains(SCHEMA_URL) {
        return Err("missing or wrong $schema".into());
    }
    if !json.contains("\"name\"") || !json.contains("\"version\"") {
        return Err("identity missing".into());
    }
    for banned in [
        "\"tools\"",
        "\"resources\"",
        "\"prompts\"",
        "apiKey",
        "client_secret",
        "password",
    ] {
        if json.contains(banned) {
            return Err(format!("card must not contain {banned}"));
        }
    }
    Ok(())
}

/// Plain shape: the runtime `server/discover` answer — live,
/// per-session, the source clients prefer when card and live
/// values disagree.
pub fn plain_discover(name: &str, version: &str) -> String {
    format!(
        "{{\"name\":\"{}\",\"version\":\"{}\",\"live\":true}}",
        esc(name),
        esc(version)
    )
}

pub fn describe() -> String {
    "{\"name\":\"server-card\",\"extension\":\"server-card/SEP-2127\",\"revision\":\"beta\"}"
        .to_string()
}

pub fn handle_line(line: &str) -> Option<String> {
    if line.contains("\"ping\"") {
        return Some("{\"jsonrpc\":\"2.0\",\"result\":{}}".to_string());
    }
    if line.contains("tools/list") {
        return Some(
            "{\"jsonrpc\":\"2.0\",\"result\":{\"tools\":[{\"name\":\"generate_card\"}]}}"
                .to_string(),
        );
    }
    if line.contains("tools/call") {
        let card = build_card(&CardInput {
            name: "demo".into(),
            version: "0.1.0".into(),
            description: "demo".into(),
            ..Default::default()
        })
        .unwrap_or_default();
        return Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"result\":{{\"card\":{card}}}}}"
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
    fn input() -> CardInput {
        CardInput {
            name: "demo".into(),
            version: "1.0.0".into(),
            description: "d".into(),
            website_url: Some("https://example.invalid/".into()),
            remote_url: Some("https://example.invalid/mcp".into()),
            protocol_versions: vec!["2026-07-28".into()],
            ..Default::default()
        }
    }
    // validation half
    #[test]
    fn remote_card_validates() {
        let c = build_card(&input()).unwrap();
        validate_card(&c).unwrap();
        assert!(c.contains("\"remotes\""));
    }
    #[test]
    fn stdio_member_gets_no_invented_endpoint() {
        let mut i = input();
        i.remote_url = None;
        let c = build_card(&i).unwrap();
        assert!(
            !c.contains("remotes"),
            "stdio card must not invent an endpoint: {c}"
        );
        validate_card(&c).unwrap();
    }
    // adversarial half
    #[test]
    fn empty_identity_refused() {
        assert!(build_card(&CardInput::default()).is_err());
    }
    #[test]
    fn credential_material_refused() {
        let c = "{\"$schema\":\"https://static.modelcontextprotocol.io/schemas/v1/server-card.schema.json\",\"name\":\"x\",\"version\":\"1\",\"apiKey\":\"k\"}";
        assert!(validate_card(c).is_err());
    }
    #[test]
    fn primitive_listing_refused() {
        let c = "{\"$schema\":\"https://static.modelcontextprotocol.io/schemas/v1/server-card.schema.json\",\"name\":\"x\",\"version\":\"1\",\"tools\":[]}";
        assert!(validate_card(c).is_err());
    }
}
