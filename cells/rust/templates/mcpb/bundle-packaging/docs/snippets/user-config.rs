// Snippet: secrets are user_config prompted at install time —
// never values embedded in the bundle.
fn main() {
    let user_config = "{\"api_key\":{\"type\":\"string\",\"sensitive\":true}}";
    assert!(user_config.contains("sensitive"));
    println!("config declares the prompt, not the secret");
}
