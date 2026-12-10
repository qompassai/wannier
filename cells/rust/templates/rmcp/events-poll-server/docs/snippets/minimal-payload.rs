// Snippet: event payloads are untrusted data. Carry the minimum
// in the payload; fetch detail through tools, never instructions.
fn main() {
    let payload = "{\"eventId\":7,\"name\":\"verdict.landed\"}";
    assert!(!payload.contains("instruction"));
    println!("minimal payload: {payload}");
}
