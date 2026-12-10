// Snippet: a stdio-only member's card carries identity only —
// no `remotes` block is invented for an endpoint that does not exist.
fn main() {
    let card = "{\"name\":\"demo\",\"version\":\"1.0.0\"}";
    assert!(!card.contains("remotes"));
    println!("identity-only card: {card}");
}
