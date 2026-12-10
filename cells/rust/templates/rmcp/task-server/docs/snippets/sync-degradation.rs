// Snippet: graceful degradation — no negotiation, no task.
// The server answers synchronously with the plain result bytes.
fn plain_work(input: &str) -> String { format!("done:{input}") }
fn call(negotiated: bool, input: &str) -> String {
    if negotiated { format!("task handle for {input} (see tasks/get)") } else { plain_work(input) }
}
fn main() {
    assert_eq!(call(false, "x"), "done:x");
    println!("unnegotiated clients get the synchronous result, unchanged");
}
