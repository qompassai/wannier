//! Answers: collection (B-9 precedence), typed parsing, and the
//! canonical answers file (B-14, E-1.3, E-2.2).

use crate::config::{CellConfig, Question};
use crate::render::{context, Answers};
use crate::{exit, WResult, Werr};
use serde_yaml::{Mapping, Value};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

pub const HEADER: &str =
    "# wannier answers — generated content; changes here will be overwritten.\n\
     # Hand-editing this file is unsupported: update trusts it as the record\n\
     # of what was rendered.\n";

#[derive(Debug, Clone)]
pub struct AnswersFile {
    pub src_path: String,
    pub commit: String,
    pub cell: Option<String>,
    pub spine: Option<String>,
    pub gap: Option<String>,
    pub answers: Answers,
    pub oplog: Vec<String>,
}

pub fn write_answers_file(path: &Path, af: &AnswersFile) -> WResult<()> {
    // Canonical serialisation (E-1.3): one mapping, keys sorted.
    let mut all: BTreeMap<String, Value> = BTreeMap::new();
    for (k, v) in &af.answers {
        all.insert(k.clone(), v.clone());
    }
    all.insert("_commit".into(), Value::String(af.commit.clone()));
    all.insert("_src_path".into(), Value::String(af.src_path.clone()));
    if let Some(c) = &af.cell {
        all.insert("_cell".into(), Value::String(c.clone()));
    }
    if let Some(s) = &af.spine {
        all.insert("_spine".into(), Value::String(s.clone()));
    }
    if let Some(g) = &af.gap {
        all.insert("_gap".into(), Value::String(g.clone()));
    }
    if !af.oplog.is_empty() {
        all.insert(
            "_oplog".into(),
            Value::Sequence(af.oplog.iter().cloned().map(Value::String).collect()),
        );
    }
    let mut map = Mapping::new();
    for (k, v) in all {
        map.insert(Value::String(k), v);
    }
    let mut text = String::from(HEADER);
    text.push_str(&serde_yaml::to_string(&Value::Mapping(map))?);
    std::fs::write(path, text)?;
    Ok(())
}

pub fn read_answers_file(path: &Path) -> WResult<AnswersFile> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| Werr::broken(format!("cannot read answers file {}: {e}", path.display())))?;
    let doc: Value = serde_yaml::from_str(&text)
        .map_err(|e| Werr::broken(format!("answers file is not valid YAML: {e}")))?;
    let m = doc
        .as_mapping()
        .ok_or_else(|| Werr::broken("answers file: top level must be a mapping"))?;
    let get_str = |k: &str| -> Option<String> {
        m.get(Value::String(k.to_string())).and_then(|v| match v {
            Value::String(s) => Some(s.clone()),
            _ => None,
        })
    };
    let src_path =
        get_str("_src_path").ok_or_else(|| Werr::broken("answers file missing `_src_path`"))?;
    let commit =
        get_str("_commit").ok_or_else(|| Werr::broken("answers file missing `_commit`"))?;
    let mut answers = Answers::new();
    for (k, v) in m {
        if let Value::String(name) = k {
            if !name.starts_with('_') {
                answers.insert(name.clone(), v.clone());
            }
        }
    }
    let oplog = match m.get(Value::String("_oplog".into())) {
        Some(Value::Sequence(seq)) => seq
            .iter()
            .filter_map(|v| match v {
                Value::String(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    Ok(AnswersFile {
        src_path,
        commit,
        cell: get_str("_cell"),
        spine: get_str("_spine"),
        gap: get_str("_gap"),
        answers,
        oplog,
    })
}

/// Parse a user-supplied string into a typed answer value (B-6).
pub fn parse_typed(q: &Question, raw: &str, name: &str) -> WResult<Value> {
    if q.multiselect {
        let items: Vec<String> = if raw.trim_start().starts_with('[') {
            let v: Value = serde_yaml::from_str(raw)
                .map_err(|e| Werr::new(exit::MISSING_ANSWERS, format!("answer `{name}`: {e}")))?;
            match v {
                Value::Sequence(seq) => seq
                    .iter()
                    .map(|x| match x {
                        Value::String(s) => s.clone(),
                        other => serde_yaml::to_string(other)
                            .unwrap_or_default()
                            .trim()
                            .to_string(),
                    })
                    .collect(),
                _ => {
                    return Err(Werr::new(
                        exit::MISSING_ANSWERS,
                        format!("answer `{name}`: multiselect needs a list"),
                    ))
                }
            }
        } else {
            raw.split(',').map(|s| s.trim().to_string()).collect()
        };
        let mut single = q.clone();
        single.multiselect = false;
        let mut out = Vec::new();
        for item in items {
            out.push(parse_typed(&single, &item, name)?);
        }
        return Ok(Value::Sequence(out));
    }
    let v = match q.qtype.as_str() {
        "str" => Value::String(raw.to_string()),
        "int" => {
            let n: i64 = raw.trim().parse().map_err(|_| {
                Werr::new(
                    exit::MISSING_ANSWERS,
                    format!("answer `{name}`: `{raw}` is not an int"),
                )
            })?;
            Value::Number(n.into())
        }
        "float" => {
            let n: f64 = raw.trim().parse().map_err(|_| {
                Werr::new(
                    exit::MISSING_ANSWERS,
                    format!("answer `{name}`: `{raw}` is not a float"),
                )
            })?;
            serde_yaml::to_value(n)?
        }
        "bool" => match raw.trim() {
            "true" => Value::Bool(true),
            "false" => Value::Bool(false),
            other => {
                return Err(Werr::new(
                    exit::MISSING_ANSWERS,
                    format!("answer `{name}`: `{other}` is not a bool (true/false)"),
                ))
            }
        },
        "json" => {
            let j: serde_json::Value = serde_json::from_str(raw).map_err(|e| {
                Werr::new(
                    exit::MISSING_ANSWERS,
                    format!("answer `{name}`: invalid json: {e}"),
                )
            })?;
            serde_yaml::to_value(j)?
        }
        "yaml" => serde_yaml::from_str(raw).map_err(|e| {
            Werr::new(
                exit::MISSING_ANSWERS,
                format!("answer `{name}`: invalid yaml: {e}"),
            )
        })?,
        _ => Value::String(raw.to_string()),
    };
    Ok(v)
}

fn value_eq(a: &Value, b: &Value) -> bool {
    a == b
}

fn validate_choices(q: &Question, v: &Value, name: &str) -> WResult<()> {
    if let Some(choices) = &q.choices {
        let vals: Vec<&Value> = match v {
            Value::Sequence(seq) => seq.iter().collect(),
            single => vec![single],
        };
        for val in vals {
            if !choices.iter().any(|c| value_eq(c, val)) {
                return Err(Werr::new(
                    exit::MISSING_ANSWERS,
                    format!("answer `{name}`: value is not one of the declared choices"),
                ));
            }
        }
    }
    Ok(())
}

/// Evaluate a question's `when` against the answers so far (B-6).
/// A template expression is rendered; literal "true"/"false" also work.
fn when_allows(q: &Question, so_far: &Answers) -> WResult<bool> {
    let Some(w) = &q.when else { return Ok(true) };
    let trimmed = w.trim();
    if !trimmed.contains('{') {
        return Ok(matches!(trimmed, "true" | "True" | "1" | "yes"));
    }
    let env = crate::render::make_env();
    let rendered = crate::render::render_str(&env, trimmed, so_far, "when")?;
    Ok(matches!(
        rendered.trim().to_ascii_lowercase().as_str(),
        "true" | "1" | "yes"
    ))
}

/// Sources of answers, in B-9 precedence order (low to high):
/// defaults -> previous answers -> answers/data files -> --data ->
/// interactive prompts (interactive only fills what is still missing).
pub struct CollectInput {
    pub previous: Option<Answers>,
    pub files: Vec<Answers>,
    pub data: Vec<(String, String)>,
    pub interactive: bool,
    pub use_defaults_silently: bool,
}

pub struct Collected {
    /// All answers, including secret ones (never written to disk).
    pub answers: Answers,
    /// The subset safe to record in the answers file.
    pub recordable: Answers,
}

pub fn collect(cfg: &CellConfig, input: &CollectInput) -> WResult<Collected> {
    // Validate --data keys up front: an unknown key is an operator
    // error, not a new answer.
    for (k, _) in &input.data {
        if !cfg.questions.iter().any(|(n, _)| n == k) {
            return Err(Werr::new(
                exit::MISSING_ANSWERS,
                format!("--data names unknown question `{k}`"),
            ));
        }
    }
    let env = crate::render::make_env();
    let mut out = Answers::new();
    let mut missing: Vec<String> = Vec::new();

    for (name, q) in &cfg.questions {
        if !when_allows(q, &out)? {
            continue;
        }
        // Highest precedence first: --data.
        let mut value: Option<Value> = None;
        if let Some((_, raw)) = input.data.iter().rev().find(|(k, _)| k == name) {
            value = Some(parse_typed(q, raw, name)?);
        }
        if value.is_none() {
            for f in input.files.iter().rev() {
                if let Some(v) = f.get(name) {
                    value = Some(v.clone());
                    break;
                }
            }
        }
        if value.is_none() {
            if let Some(prev) = &input.previous {
                if let Some(v) = prev.get(name) {
                    value = Some(v.clone());
                }
            }
        }
        if value.is_none() {
            if let Some(d) = &q.default {
                // Defaults may be templated against earlier answers
                // (B-7); supplied answers are taken literally.
                value = Some(match d {
                    Value::String(s) if s.contains('{') => {
                        let r = crate::render::render_str(
                            &env,
                            s,
                            &out,
                            &format!("default of `{name}`"),
                        )?;
                        parse_typed(q, &r, name).unwrap_or(Value::String(r))
                    }
                    other => other.clone(),
                });
            }
        }
        if value.is_none() && input.interactive && !input.use_defaults_silently {
            value = prompt(q, name)?;
        }
        match value {
            Some(v) => {
                validate_choices(q, &v, name)?;
                out.insert(name.clone(), v);
            }
            None => {
                // On update (a previous answers file exists), a secret
                // question can never be re-collected: secrets are not
                // recorded (B-6), and non-interactive update must not
                // hard-fail on a value it is forbidden to store. The
                // question is skipped; a template that renders a secret
                // will fail loudly on the undefined value instead.
                if !(input.previous.is_some() && q.secret) {
                    missing.push(name.clone());
                }
            }
        }
    }

    if !missing.is_empty() {
        return Err(Werr::new(
            exit::MISSING_ANSWERS,
            format!("missing required answers: {}", missing.join(", ")),
        ));
    }

    let mut recordable = out.clone();
    for (name, q) in &cfg.questions {
        if q.secret {
            recordable.remove(name); // B-6: secret answers are never recorded
        }
    }
    let _ = context(&recordable); // (context built from recordable+secrets at render time)
    Ok(Collected {
        answers: out,
        recordable,
    })
}

fn prompt(q: &Question, name: &str) -> WResult<Option<Value>> {
    let mut stderr = std::io::stderr();
    let help = q.help.as_deref().unwrap_or(name);
    if q.secret {
        // NOTE: terminal echo masking is prompt polish (SPEC §5.2);
        // the load-bearing rule — never recorded — is enforced in
        // `collect`. The prompt is labelled so the operator knows.
        let _ = write!(stderr, "{help} ({name}, secret, input not recorded): ");
    } else {
        let _ = write!(stderr, "{help} ({name}): ");
    }
    let _ = stderr.flush();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    let raw = line.trim();
    if raw.is_empty() {
        return Ok(None);
    }
    Ok(Some(parse_typed(q, raw, name)?))
}

/// Load an answers-shaped YAML file (--answers / --data-file).
pub fn load_answers_map(path: &Path) -> WResult<Answers> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        Werr::new(
            exit::MISSING_ANSWERS,
            format!("cannot read answers file {}: {e}", path.display()),
        )
    })?;
    let doc: Value = serde_yaml::from_str(&text)?;
    let m = doc
        .as_mapping()
        .ok_or_else(|| Werr::new(exit::MISSING_ANSWERS, "answers file must be a mapping"))?;
    let mut out = Answers::new();
    for (k, v) in m {
        if let Value::String(name) = k {
            if !name.starts_with('_') {
                out.insert(name.clone(), v.clone());
            }
        }
    }
    Ok(out)
}
