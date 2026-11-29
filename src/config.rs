//! Template config (`wannier.yml`) parsing — SPEC §1.1–1.2, §2.

use crate::{exit, WResult, Werr};
use serde_yaml::{Mapping, Value};
use std::path::Path;

pub const CONFIG_NAME: &str = "wannier.yml";
pub const DEFAULT_ANSWERS_FILE: &str = ".wannier-answers.yml";
pub const DEFAULT_SUFFIX: &str = ".jinja";

#[derive(Debug, Clone)]
pub struct Question {
    pub qtype: String,
    pub help: Option<String>,
    pub default: Option<Value>,
    pub choices: Option<Vec<Value>>,
    pub multiselect: bool,
    pub secret: bool,
    pub when: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TaskCfg {
    pub command: String,
    pub deterministic: bool,
}

#[derive(Debug, Clone)]
pub struct SpineCfg {
    pub version: String,
    pub required: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct PublishCfg {
    pub ecosystem: String,
    pub identity: Option<String>,
    pub cues: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct GapDetail {
    pub unblocks: String,
    pub obtaining: String,
    pub todo: String,
    pub chain: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CellConfig {
    pub min_version: Option<String>,
    pub answers_file: String,
    pub subdirectory: Option<String>,
    pub exclude: Vec<String>,
    pub templates_suffix: String,
    pub skip_if_exists: Vec<String>,
    pub tasks: Vec<TaskCfg>,
    pub tasks_agent_safe: bool,
    pub spine: Option<SpineCfg>,
    pub publish: Option<PublishCfg>,
    pub gap: Option<String>,
    pub gap_detail: Option<GapDetail>,
    /// Questions in declaration order (B-9 / templated defaults need it).
    pub questions: Vec<(String, Question)>,
}

fn str_of(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn str_list(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Sequence(seq)) => seq.iter().filter_map(str_of).collect(),
        Some(other) => str_of(other).into_iter().collect(),
        None => Vec::new(),
    }
}

fn get<'a>(m: &'a Mapping, key: &str) -> Option<&'a Value> {
    m.get(Value::String(key.to_string()))
}

/// Load and validate a cell config from a parsed YAML document.
pub fn parse_config(doc: &Value) -> WResult<CellConfig> {
    let m = doc
        .as_mapping()
        .ok_or_else(|| Werr::invalid("wannier.yml: top level must be a mapping"))?;

    let mut questions = Vec::new();
    if let Some(qv) = get(m, "questions") {
        let qm = qv
            .as_mapping()
            .ok_or_else(|| Werr::invalid("wannier.yml: `questions` must be a mapping"))?;
        for (k, v) in qm {
            let name = str_of(k)
                .ok_or_else(|| Werr::invalid("wannier.yml: question names must be strings"))?;
            if name.starts_with('_') {
                return Err(Werr::invalid(format!(
                    "question name `{name}` is reserved (leading underscore)"
                )));
            }
            let qmap = v
                .as_mapping()
                .ok_or_else(|| Werr::invalid(format!("question `{name}` must be a mapping")))?;
            let qtype = get(qmap, "type")
                .and_then(str_of)
                .unwrap_or_else(|| "str".to_string());
            match qtype.as_str() {
                "bool" | "float" | "int" | "json" | "str" | "yaml" => {}
                other => {
                    return Err(Werr::invalid(format!(
                        "question `{name}`: unknown type `{other}`"
                    )))
                }
            }
            questions.push((
                name,
                Question {
                    qtype,
                    help: get(qmap, "help").and_then(str_of),
                    default: get(qmap, "default").cloned(),
                    choices: get(qmap, "choices").and_then(|c| match c {
                        Value::Sequence(seq) => Some(seq.clone()),
                        _ => None,
                    }),
                    multiselect: get(qmap, "multiselect")
                        .and_then(|b| b.as_bool())
                        .unwrap_or(false),
                    secret: get(qmap, "secret")
                        .and_then(|b| b.as_bool())
                        .unwrap_or(false),
                    when: get(qmap, "when").and_then(str_of),
                },
            ));
        }
    }

    let tasks = match get(m, "_tasks") {
        Some(Value::Sequence(seq)) => {
            let mut out = Vec::new();
            for t in seq {
                match t {
                    Value::String(s) => out.push(TaskCfg {
                        command: s.clone(),
                        deterministic: false,
                    }),
                    Value::Mapping(tm) => out.push(TaskCfg {
                        command: get(tm, "command")
                            .and_then(str_of)
                            .ok_or_else(|| Werr::invalid("_tasks entry missing `command`"))?,
                        deterministic: get(tm, "deterministic")
                            .and_then(|b| b.as_bool())
                            .unwrap_or(false),
                    }),
                    _ => return Err(Werr::invalid("_tasks entries must be strings or mappings")),
                }
            }
            out
        }
        _ => Vec::new(),
    };

    let spine = match get(m, "_spine") {
        Some(Value::Mapping(sm)) => Some(SpineCfg {
            version: get(sm, "version")
                .and_then(str_of)
                .unwrap_or_else(|| "1".into()),
            required: str_list(get(sm, "required")),
        }),
        _ => None,
    };

    let publish = match get(m, "_publish") {
        Some(Value::Mapping(pm)) => Some(PublishCfg {
            ecosystem: get(pm, "ecosystem")
                .and_then(str_of)
                .ok_or_else(|| Werr::invalid("_publish missing `ecosystem`"))?,
            identity: get(pm, "identity").and_then(str_of),
            cues: str_list(get(pm, "cues")),
        }),
        _ => None,
    };

    let gap_detail = match get(m, "gap_detail") {
        Some(Value::Mapping(gm)) => Some(GapDetail {
            unblocks: get(gm, "unblocks").and_then(str_of).unwrap_or_default(),
            obtaining: get(gm, "obtaining").and_then(str_of).unwrap_or_default(),
            todo: get(gm, "todo").and_then(str_of).unwrap_or_default(),
            chain: str_list(get(gm, "chain")),
        }),
        _ => None,
    };

    Ok(CellConfig {
        min_version: get(m, "_min_version").and_then(str_of),
        answers_file: get(m, "_answers_file")
            .and_then(str_of)
            .unwrap_or_else(|| DEFAULT_ANSWERS_FILE.to_string()),
        subdirectory: get(m, "_subdirectory").and_then(str_of),
        exclude: str_list(get(m, "_exclude")),
        templates_suffix: get(m, "_templates_suffix")
            .and_then(str_of)
            .unwrap_or_else(|| DEFAULT_SUFFIX.to_string()),
        skip_if_exists: str_list(get(m, "_skip_if_exists")),
        tasks,
        tasks_agent_safe: get(m, "_tasks_agent_safe")
            .and_then(|b| b.as_bool())
            .unwrap_or(false),
        spine,
        publish,
        gap: get(m, "gap").and_then(str_of),
        gap_detail,
        questions,
    })
}

/// Read `wannier.yml` from a cell directory.
pub fn load_config(cell_dir: &Path) -> WResult<CellConfig> {
    let path = cell_dir.join(CONFIG_NAME);
    let text = std::fs::read_to_string(&path).map_err(|e| {
        Werr::new(
            exit::INVALID_TEMPLATE,
            format!("cannot read {}: {e}", path.display()),
        )
    })?;
    let doc: Value = serde_yaml::from_str(&text)?;
    parse_config(&doc)
}

/// Enforce `_min_version` (B-10): generation aborts when the running
/// tool is older than the template's minimum.
pub fn check_min_version(cfg: &CellConfig) -> WResult<()> {
    if let Some(min) = &cfg.min_version {
        let want = semver::Version::parse(min)
            .map_err(|e| Werr::invalid(format!("_min_version `{min}` is not semver: {e}")))?;
        let have = semver::Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
        if have < want {
            return Err(Werr::invalid(format!(
                "template requires wannier >= {min}, running {have}"
            )));
        }
    }
    Ok(())
}
