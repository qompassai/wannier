//! The structured run report (E-6.3): `--json` is the contract
//! agents consume; the human rendering is presentation only.

use serde::Serialize;

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub operation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap: Option<GapNotice>,
    pub files_written: Vec<String>,
    pub files_changed: Vec<String>,
    pub files_deleted: Vec<String>,
    pub conflicts: Vec<String>,
    pub tasks_run: Vec<String>,
    pub publish_cues: Vec<String>,
    /// verify drift entries: "path: identical|modified|missing — respected"
    pub drift: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_available: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_commit: Option<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct GapNotice {
    pub register: String,
    pub entry: String,
}

impl Report {
    pub fn new(operation: &str) -> Self {
        Report {
            operation: operation.to_string(),
            ..Default::default()
        }
    }

    pub fn emit(&self, json: bool) {
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".into())
            );
        } else {
            self.print_human();
        }
    }

    fn print_human(&self) {
        println!("wannier {}", self.operation);
        if let Some(s) = &self.source {
            println!("  source: {s}");
        }
        if let Some(c) = &self.commit {
            println!("  commit: {c}");
        }
        if let Some(g) = &self.gap {
            println!(
                "  GAP-DOCUMENTED: {} (register {}) — rendered a stub, not a skeleton",
                g.entry, g.register
            );
        }
        for f in &self.files_written {
            println!("  wrote {f}");
        }
        for f in &self.files_changed {
            println!("  changed {f}");
        }
        for f in &self.files_deleted {
            println!("  deleted {f}");
        }
        for c in &self.conflicts {
            println!("  CONFLICT {c} (see {c}.rej)");
        }
        for t in &self.tasks_run {
            println!("  task: {t}");
        }
        for d in &self.drift {
            println!("  drift: {d}");
        }
        if let Some(u) = self.update_available {
            println!("  update: {}", if u { "available" } else { "up to date" });
        }
        if !self.publish_cues.is_empty() {
            println!("  publish cues:");
            for c in &self.publish_cues {
                println!("    - {c}");
            }
        }
        for n in &self.notes {
            println!("  note: {n}");
        }
    }
}
