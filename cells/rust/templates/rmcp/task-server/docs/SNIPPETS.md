# Snippets — task-server

Each snippet is a file under `docs/snippets/`; the gate
compiles every file with `rustc` (edition 2021).

## Create + poll to terminal

```rust
// Snippet: create a task and poll it to a terminal state.
// Standalone fragment of the payload core's shape (rustc-compilable).
#[derive(PartialEq, Debug)]
enum Status { Working, Completed }
fn main() {
    // CreateTaskResult: the handle exists before the work runs.
    let task_id = "task-1";
    let mut status = Status::Working;
    let mut polls = 0;
    while status != Status::Completed {
        polls += 1;
        if polls == 2 { status = Status::Completed; } // worker finished
    }
    println!("{task_id} completed after {polls} polls");
}
```

## Graceful degradation

```rust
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
```
