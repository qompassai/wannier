//! MCP Tasks core (`io.modelcontextprotocol/tasks`, Beta -> Core):
//! durable task handles over long-running tool work.
//! Re-derived from the extension's published shape (ext-tasks
//! @ 09781e8, Apache-2.0); no upstream code is copied — the store
//! is estate code written against the audit's mechanism summary.
use std::collections::BTreeMap;

pub const EXT_ID: &str = "io.modelcontextprotocol/tasks";
pub const POLL_MS: u64 = 250;
pub const TTL_MS: u64 = 900_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Working,
    InputRequired,
    Completed,
    Failed,
    Cancelled,
}
impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Working => "working",
            Status::InputRequired => "input_required",
            Status::Completed => "completed",
            Status::Failed => "failed",
            Status::Cancelled => "cancelled",
        }
    }
    pub fn terminal(self) -> bool {
        matches!(self, Status::Completed | Status::Failed | Status::Cancelled)
    }
}

#[derive(Clone, Debug)]
pub struct Task {
    pub id: String,
    pub status: Status,
    pub result: Option<String>,
    pub error: Option<String>,
    pub input_requests: BTreeMap<String, String>,
    pub poll_ms: u64,
    pub ttl_ms: u64,
}

#[derive(Default)]
pub struct Store {
    tasks: Vec<Task>,
    next: u64,
}

impl Store {
    pub fn new() -> Self {
        Store::default()
    }
    /// Extension shape, step 1: create the durable handle BEFORE
    /// the work runs (the task exists before the response is sent).
    pub fn create(&mut self, _tool: &str) -> String {
        self.next += 1;
        let id = format!("task-{}", self.next);
        self.tasks.push(Task {
            id: id.clone(),
            status: Status::Working,
            result: None,
            error: None,
            input_requests: BTreeMap::new(),
            poll_ms: POLL_MS,
            ttl_ms: TTL_MS,
        });
        id
    }
    pub fn get(&self, id: &str) -> Option<Task> {
        self.tasks.iter().find(|t| t.id == id).cloned()
    }
    fn find_mut(&mut self, id: &str) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == id)
    }
    pub fn complete(&mut self, id: &str, result: String) -> Result<(), String> {
        let t = self
            .find_mut(id)
            .ok_or_else(|| format!("unknown task {id}"))?;
        if t.status.terminal() {
            return Err(format!("task {id} is terminal ({})", t.status.as_str()));
        }
        t.status = Status::Completed;
        t.result = Some(result);
        Ok(())
    }
    pub fn fail(&mut self, id: &str, error: String) -> Result<(), String> {
        let t = self
            .find_mut(id)
            .ok_or_else(|| format!("unknown task {id}"))?;
        if t.status.terminal() {
            return Err(format!("task {id} is terminal ({})", t.status.as_str()));
        }
        t.status = Status::Failed;
        t.error = Some(error);
        Ok(())
    }
    /// Operator hold: the phlowgard-shaped pause. The task waits
    /// in `input_required` until `update` supplies the input.
    pub fn request_input(&mut self, id: &str, key: &str, prompt: &str) -> Result<(), String> {
        let t = self
            .find_mut(id)
            .ok_or_else(|| format!("unknown task {id}"))?;
        if t.status != Status::Working {
            return Err(format!("task {id} is not working"));
        }
        t.status = Status::InputRequired;
        t.input_requests.insert(key.to_string(), prompt.to_string());
        Ok(())
    }
    pub fn update(&mut self, id: &str) -> Result<(), String> {
        let t = self
            .find_mut(id)
            .ok_or_else(|| format!("unknown task {id}"))?;
        if t.status != Status::InputRequired {
            return Err(format!("task {id} is not input_required"));
        }
        t.status = Status::Working;
        t.input_requests.clear();
        Ok(())
    }
    /// Cooperative cancel: terminal tasks refuse.
    pub fn cancel(&mut self, id: &str) -> Result<(), String> {
        let t = self
            .find_mut(id)
            .ok_or_else(|| format!("unknown task {id}"))?;
        if t.status.terminal() {
            return Err(format!("task {id} is terminal ({})", t.status.as_str()));
        }
        t.status = Status::Cancelled;
        Ok(())
    }
}

/// Plain tool-call shape: the workload, run synchronously.
pub fn plain_work(input: &str) -> String {
    format!("done:{input}")
}

/// Graceful degradation: when the client did not negotiate the
/// extension, the server answers synchronously with the plain
/// result — same bytes, no task handle.
pub fn call_tool(store: &mut Store, input: &str, negotiated: bool) -> String {
    if !negotiated {
        return plain_work(input);
    }
    let id = store.create("long_work");
    // The worker step is modelled synchronously in the template;
    // a real server runs it on its job fabric and completes later.
    let r = plain_work(input);
    let _ = store.complete(&id, r);
    format!("task:{id}")
}

pub fn describe() -> String {
    format!("{{\"name\":\"task-server\",\"extension\":\"{EXT_ID}\",\"revision\":\"beta\"}}")
}

pub fn handle_line(line: &str) -> Option<String> {
    if line.contains("\"ping\"") {
        return Some("{\"jsonrpc\":\"2.0\",\"result\":{}}".to_string());
    }
    if line.contains("server/discover") {
        return Some(format!(
            "{{\"jsonrpc\":\"2.0\",\"result\":{{\"extensions\":{{\"{EXT_ID}\":{{}}}}}}}}"
        ));
    }
    if line.contains("tools/list") {
        return Some(
            "{\"jsonrpc\":\"2.0\",\"result\":{\"tools\":[{\"name\":\"long_work\"}]}}".to_string(),
        );
    }
    if line.contains("tasks/get") {
        return Some("{\"jsonrpc\":\"2.0\",\"result\":{\"resultType\":\"task\"}}".to_string());
    }
    Some(
        "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32601,\"message\":\"method not found\"}}"
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    // validation half
    #[test]
    fn lifecycle() {
        let mut s = Store::new();
        let id = s.create("long_work");
        assert_eq!(s.get(&id).unwrap().status, Status::Working);
        s.complete(&id, plain_work("x")).unwrap();
        let t = s.get(&id).unwrap();
        assert_eq!(t.status, Status::Completed);
        assert_eq!(t.result.as_deref(), Some("done:x"));
    }
    #[test]
    fn input_required_round_trip() {
        let mut s = Store::new();
        let id = s.create("long_work");
        s.request_input(&id, "approve", "may this run?").unwrap();
        assert_eq!(s.get(&id).unwrap().status, Status::InputRequired);
        s.update(&id).unwrap();
        assert_eq!(s.get(&id).unwrap().status, Status::Working);
    }
    #[test]
    fn unnegotiated_degrades_to_sync() {
        let mut s = Store::new();
        assert_eq!(call_tool(&mut s, "abc", false), "done:abc");
    }
    // adversarial half
    #[test]
    fn terminal_refuses_further_transitions() {
        let mut s = Store::new();
        let id = s.create("long_work");
        s.cancel(&id).unwrap();
        assert!(s.complete(&id, "late".into()).is_err());
        assert!(s.cancel(&id).is_err());
    }
    #[test]
    fn unknown_task_refused() {
        let mut s = Store::new();
        assert!(s.get("task-99").is_none());
        assert!(s.update("task-99").is_err());
    }
}
