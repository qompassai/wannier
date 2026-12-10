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
