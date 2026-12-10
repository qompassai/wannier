//! MCP Events (`io.modelcontextprotocol/events`, Beta, SEP-3415)
//! — POLL MODE ONLY. Push (`events/stream`) and webhook
//! (`events/subscribe`) are deliberately not implemented: a
//! webhook makes a fleet server dial out to client URLs, an
//! SSRF-shaped surface excluded by Owner ruling (2026-12-09).
//! Re-derived from the audit's mechanism summary + SEP-3415.
pub const EXT_ID: &str = "io.modelcontextprotocol/events";
pub const DELIVERY_MODES: &[&str] = &["poll"];
pub const MAX_AGE_MS: u64 = 3_600_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub id: u64,
    pub name: String,
    pub timestamp_ms: u64,
    pub data: String,
}

#[derive(Default)]
pub struct Log {
    events: Vec<Event>,
    next: u64,
    floor: u64,
}

pub struct PollPage {
    pub events: Vec<Event>,
    pub cursor: u64,
    pub truncated: bool,
}

impl Log {
    pub fn new() -> Self {
        Log::default()
    }
    pub fn append(&mut self, name: &str, timestamp_ms: u64, data: &str) -> u64 {
        self.next += 1;
        self.events.push(Event {
            id: self.next,
            name: name.to_string(),
            timestamp_ms,
            data: data.to_string(),
        });
        self.next
    }
    /// Retention: drop events older than the replay bound; the
    /// floor records the gap so polls can report `truncated`.
    pub fn prune(&mut self, now_ms: u64) {
        let cut = now_ms.saturating_sub(MAX_AGE_MS);
        if let Some(first) = self.events.iter().position(|e| e.timestamp_ms >= cut) {
            if first > 0 {
                self.floor = self.events[first - 1].id;
                self.events.drain(..first);
            }
        }
    }
    pub fn list_types(&self) -> Vec<String> {
        let mut v: Vec<String> = self.events.iter().map(|e| e.name.clone()).collect();
        v.sort();
        v.dedup();
        v
    }
    /// `events/poll`: stateless; at-least-once via cursor +
    /// `eventId` deduplication on the client side.
    pub fn poll(&self, name: &str, cursor: u64, limit: usize) -> PollPage {
        let truncated = cursor < self.floor;
        let events: Vec<Event> = self
            .events
            .iter()
            .filter(|e| e.name == name && e.id > cursor)
            .take(limit)
            .cloned()
            .collect();
        let next_cursor = events.last().map(|e| e.id).unwrap_or(cursor);
        PollPage {
            events,
            cursor: next_cursor,
            truncated,
        }
    }
}

/// Plain shape: read the whole current state file equivalent —
/// the latest event of a type, no cursor, no history.
pub fn plain_latest(log: &Log, name: &str) -> Option<Event> {
    log.poll(name, 0, usize::MAX).events.last().cloned()
}

pub fn describe() -> String {
    format!("{{\"name\":\"events-poll-server\",\"extension\":\"{EXT_ID}\",\"revision\":\"beta\",\"deliveryModes\":[\"poll\"]}}")
}

pub fn handle_line(line: &str) -> Option<String> {
    if line.contains("\"ping\"") {
        return Some("{\"jsonrpc\":\"2.0\",\"result\":{}}".to_string());
    }
    if line.contains("events/list") {
        return Some("{\"jsonrpc\":\"2.0\",\"result\":{\"events\":[{\"name\":\"verdict.landed\",\"deliveryModes\":[\"poll\"]}]}}".to_string());
    }
    if line.contains("events/poll") {
        return Some(
            "{\"jsonrpc\":\"2.0\",\"result\":{\"events\":[],\"truncated\":false}}".to_string(),
        );
    }
    // events/stream and events/subscribe fall through to -32601:
    // the modes do not exist in this template, by ruling.
    Some(
        "{\"jsonrpc\":\"2.0\",\"error\":{\"code\":-32601,\"message\":\"method not found\"}}"
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn log() -> Log {
        let mut l = Log::new();
        l.append("verdict.landed", 100, "a");
        l.append("verdict.landed", 200, "b");
        l.append("drift.found", 300, "c");
        l
    }
    // validation half
    #[test]
    fn poll_is_incremental_and_typed() {
        let l = log();
        let p1 = l.poll("verdict.landed", 0, 10);
        assert_eq!(p1.events.len(), 2);
        let p2 = l.poll("verdict.landed", p1.cursor, 10);
        assert!(p2.events.is_empty());
        assert_eq!(l.list_types(), vec!["drift.found", "verdict.landed"]);
    }
    #[test]
    fn truncated_signals_unrecoverable_gap() {
        let mut l = log();
        l.append("verdict.landed", 10_000_000, "late");
        l.prune(10_000_000);
        let p = l.poll("verdict.landed", 0, 10);
        assert!(p.truncated);
    }
    // adversarial half
    #[test]
    fn only_poll_mode_exists() {
        assert_eq!(DELIVERY_MODES, &["poll"]);
        let r = handle_line("{\"method\":\"events/subscribe\"}").unwrap();
        assert!(
            r.contains("-32601"),
            "webhook subscribe must not exist: {r}"
        );
        let r2 = handle_line("{\"method\":\"events/stream\"}").unwrap();
        assert!(r2.contains("-32601"), "push stream must not exist: {r2}");
    }
}
