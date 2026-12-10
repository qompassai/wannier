// Snippet: cards are public metadata — refuse credential material
// and primitive listings at generation time.
fn validate(card: &str) -> Result<(), String> {
    for banned in ["apiKey", "client_secret", "\"tools\""] {
        if card.contains(banned) { return Err(format!("must not contain {banned}")); }
    }
    Ok(())
}
fn main() { assert!(validate("{\"apiKey\":\"k\"}").is_err()); println!("refusal works"); }
