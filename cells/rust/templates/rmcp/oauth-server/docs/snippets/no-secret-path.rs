// Snippet: there is no client-secret path. A secret
// presentation is a refusal, not a fallback branch.
fn authenticate(method: &str) -> Result<(), String> {
    if method != "private_key_jwt" { return Err("invalid_client".into()); }
    Ok(())
}
fn main() { assert!(authenticate("client_secret_basic").is_err()); println!("secret refused"); }
