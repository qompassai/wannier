// Minimal SHA-256 (FIPS 180-4), std-only, for digest manifests.
pub mod sha256 {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    pub fn digest_hex(data: &[u8]) -> String {
        let mut h: [u32; 8] = [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
            0x5be0cd19,
        ];
        let bitlen = (data.len() as u64) * 8;
        let mut msg = data.to_vec();
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bitlen.to_be_bytes());
        for chunk in msg.chunks_exact(64) {
            let mut wv = [0u32; 64];
            for i in 0..16 {
                wv[i] = u32::from_be_bytes([
                    chunk[4 * i],
                    chunk[4 * i + 1],
                    chunk[4 * i + 2],
                    chunk[4 * i + 3],
                ]);
            }
            for i in 16..64 {
                let s0 =
                    wv[i - 15].rotate_right(7) ^ wv[i - 15].rotate_right(18) ^ (wv[i - 15] >> 3);
                let s1 =
                    wv[i - 2].rotate_right(17) ^ wv[i - 2].rotate_right(19) ^ (wv[i - 2] >> 10);
                wv[i] = wv[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(wv[i - 7])
                    .wrapping_add(s1);
            }
            let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
                (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
            for i in 0..64 {
                let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                let ch = (e & f) ^ ((!e) & g);
                let t1 = hh
                    .wrapping_add(s1)
                    .wrapping_add(ch)
                    .wrapping_add(K[i])
                    .wrapping_add(wv[i]);
                let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                hh = g;
                g = f;
                f = e;
                e = d.wrapping_add(t1);
                d = c;
                c = b;
                b = a;
                a = t1.wrapping_add(t2);
            }
            h[0] = h[0].wrapping_add(a);
            h[1] = h[1].wrapping_add(b);
            h[2] = h[2].wrapping_add(c);
            h[3] = h[3].wrapping_add(d);
            h[4] = h[4].wrapping_add(e);
            h[5] = h[5].wrapping_add(f);
            h[6] = h[6].wrapping_add(g);
            h[7] = h[7].wrapping_add(hh);
        }
        h.iter().map(|x| format!("{x:08x}")).collect()
    }
}

// MCPB bundle packaging — a CROSS-CUTTING add-on, not a server.
// Any server template in this family can adopt it: a bundle is
// a zip-shaped layout whose root carries `manifest.json`
// describing the server, its entry point, and its user config.
// Shape re-derived from modelcontextprotocol/mcpb @ 70fe3b3
// (mixed Apache-2.0-new / MIT-existing licence, NOASSERTION:
// manifest field facts only, no text or code taken).

pub const MANIFEST_VERSION: &str = "0.3";
pub const SERVER_TYPES: &[&str] = &["node", "python", "binary", "uv"];

pub fn required_layout() -> Vec<&'static str> {
    vec![
        "manifest.json",
        "server/",
        "icon.png (optional)",
        "assets/ (optional)",
    ]
}

/// Validate the manifest's required shape. The checker is
/// deliberately structural: presence + vocabulary, no JSON
/// parser dependency in the template core.
pub fn validate_manifest(json: &str) -> Result<(), String> {
    for field in [
        "\"manifest_version\"",
        "\"name\"",
        "\"version\"",
        "\"description\"",
        "\"author\"",
        "\"server\"",
        "\"entry_point\"",
    ] {
        if !json.contains(field) {
            return Err(format!("manifest missing {field}"));
        }
    }
    if !json.contains("\"manifest_version\":\"0.3\"")
        && !json.contains("\"manifest_version\": \"0.3\"")
    {
        return Err("manifest_version must be 0.3".to_string());
    }
    let ty = SERVER_TYPES.iter().find(|t| {
        json.contains(&format!("\"type\":\"{t}\"")) || json.contains(&format!("\"type\": \"{t}\""))
    });
    if ty.is_none() {
        return Err("server.type must be one of node|python|binary|uv".to_string());
    }
    for banned in ["client_secret", "api_key"] {
        if json.contains(banned) {
            return Err(format!(
                "manifest must not embed {banned}; secrets are user_config, prompted at install"
            ));
        }
    }
    Ok(())
}

/// The bundle digest record: one SHA-256 per file, so an
/// installer (or a census) can verify a bundle byte-for-byte.
pub fn bundle_digest(files: &[(&str, &[u8])]) -> String {
    files
        .iter()
        .map(|(n, b)| format!("{}  {}", sha256::digest_hex(b), n))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Plain shape: ship the loose server directory — the user
/// hand-writes client config, paths, and environment.
pub fn plain_loose_dir() -> Vec<&'static str> {
    vec!["server binary", "a README the user must follow"]
}

pub fn describe() -> String {
    "{\"name\":\"mcpb-packaging\",\"addon\":\"mcpb\",\"manifestVersion\":\"0.3\"}".to_string()
}

pub fn handle_line(line: &str) -> Option<String> {
    if line.contains("\"ping\"") {
        return Some("{\"jsonrpc\":\"2.0\",\"result\":{}}".to_string());
    }
    if line.contains("tools/list") {
        return Some("{\"jsonrpc\":\"2.0\",\"result\":{\"tools\":[{\"name\":\"validate_manifest\"},{\"name\":\"bundle_digest\"}]}}".to_string());
    }
    Some(
        "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32601,\"message\":\"method not found\"}}"
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    const GOOD: &str = "{\"manifest_version\":\"0.3\",\"name\":\"demo\",\"version\":\"0.1.0\",\"description\":\"d\",\"author\":{\"name\":\"Qompass AI\"},\"server\":{\"type\":\"binary\",\"entry_point\":\"server/demo\"}}";
    // validation half
    #[test]
    fn good_manifest_validates_and_digest_records() {
        validate_manifest(GOOD).unwrap();
        let d = bundle_digest(&[("manifest.json", GOOD.as_bytes())]);
        assert!(d.contains("manifest.json") && d.len() > 64);
        assert!(required_layout()[0] == "manifest.json");
    }
    // adversarial half
    #[test]
    fn missing_field_and_bad_type_refused() {
        assert!(validate_manifest("{\"manifest_version\":\"0.3\"}").is_err());
        let bad = GOOD.replace("\"binary\"", "\"shell\"");
        assert!(validate_manifest(&bad).is_err());
    }
    #[test]
    fn embedded_secret_refused() {
        let bad = GOOD.replace(
            "\"description\":\"d\"",
            "\"description\":\"d\",\"api_key\":\"x\"",
        );
        assert!(validate_manifest(&bad).is_err());
    }
}
