//! Comparison harness: plain runtime discovery vs the static
//! Server Card artefact for the same member identity.
use card_core::{build_card, plain_discover, validate_card, CardInput};

#[test]
fn comparison_plain_vs_card() {
    let i = CardInput {
        name: "demo".into(),
        version: "1.0.0".into(),
        description: "d".into(),
        website_url: Some("https://example.invalid/".into()),
        ..Default::default()
    };
    let card = build_card(&i).unwrap();
    validate_card(&card).unwrap();
    let live = plain_discover("demo", "1.0.0");
    // Correctness: identity agrees; where they disagree, live wins.
    assert!(card.contains("\"name\":\"demo\"") && live.contains("\"name\":\"demo\""));
    // Round-trips: card = 1 static fetch pre-connection, reusable
    // by crawlers; discover = 1 per session, always current.
    eprintln!("comparison: card is a pre-connection static artefact (crawlable, can go stale); \
               discover is per-session live truth; the card is additive — discover is never replaced");
}
