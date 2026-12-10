// Snippet: the manifest is the bundle's contract — version,
// identity, and the server entry point in one checked document.
fn main() {
    let manifest = "{\"manifest_version\":\"0.3\",\"name\":\"demo\"}";
    assert!(manifest.contains("0.3"));
    println!("manifest shape pinned");
}
