//! The cell catalogue: wannier's registry core, shared by
//! the MCP tools (`mcp::tools`) and the CLI catalogue verbs
//! so the hand surface and the code surface execute the
//! same law — one implementation, two surfaces.
//!
//! The manifest of record is `catalogue.yml` at the
//! catalogue root (the fold programme's registry: every
//! entry names its cell path, the wannier commit that
//! introduced it in `ref`, and its origin in `source`).
//! This module extends each entry with a **freeze pin**: a
//! SHA-256 over the cell's canonical file manifest (sorted
//! `path \0 sha256(content)` lines — the same canonical
//! spirit as `render::tree_hash`, over source bytes rather
//! than rendered output). A cell whose live bytes no
//! longer hash to its pin is refused by name
//! (`WNR-FREEZE`); a slot registered ahead of its cell is
//! `pending` and refuses `WNR-PENDING` until enrolment
//! fulfils it.
//!
//! Families are the catalogue's closed taxonomy:
//! `language` (bare language cells), `template`
//! (`*-template` and template-pack cells), `harness`
//! (Harness Programme template cells), and `instrument`
//! (cells whose payload is a tool to run, not a scaffold
//! to render — `template_resolve` refuses them by name,
//! they resolve in their own tooling).

use crate::answers::CollectInput;
use crate::config;
use crate::error::{WnrError, WnrResult};
use crate::render::{self};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const CATALOGUE_FILE: &str = "catalogue.yml";
pub const CELL_FORMAT: &str = "wannier-cell/1";
pub const RESOLVED_FORMAT: &str = "resolved-scaffold/1";
pub const FAMILIES: [&str; 4] = ["harness", "instrument", "language", "template"];
/// The one Bloch content label admissible on the SFW side.
/// Boudoir's closed set is `nsfw | nsfw-pure | sfw`;
/// wannier enrols and carries `sfw` only.
pub const CONTENT_LABEL: &str = "sfw";

// ------------------------------------------------------------------ values

/// YAML → JSON value conversion (manifest and wannier.yml
/// are YAML; the MCP wire is JSON). Mapping keys that are
/// not strings are dropped, as JSON objects require.
pub fn yaml_to_json(v: &serde_yaml::Value) -> Value {
    match v {
        serde_yaml::Value::Null => Value::Null,
        serde_yaml::Value::Bool(b) => Value::Bool(*b),
        serde_yaml::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                json!(i)
            } else if let Some(u) = n.as_u64() {
                json!(u)
            } else if let Some(f) = n.as_f64() {
                serde_json::Number::from_f64(f).map_or(Value::Null, Value::Number)
            } else {
                Value::Null
            }
        }
        serde_yaml::Value::String(s) => Value::String(s.clone()),
        serde_yaml::Value::Sequence(seq) => Value::Array(seq.iter().map(yaml_to_json).collect()),
        serde_yaml::Value::Mapping(m) => {
            let mut out = Map::new();
            for (k, val) in m {
                if let serde_yaml::Value::String(ks) = k {
                    out.insert(ks.clone(), yaml_to_json(val));
                }
            }
            Value::Object(out)
        }
        serde_yaml::Value::Tagged(t) => yaml_to_json(&t.value),
    }
}

/// JSON → YAML value conversion (answers documents and
/// wannier.yml validation round-trips).
pub fn json_to_yaml(v: &Value) -> serde_yaml::Value {
    match v {
        Value::Null => serde_yaml::Value::Null,
        Value::Bool(b) => serde_yaml::Value::Bool(*b),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                serde_yaml::Value::Number(i.into())
            } else if let Some(u) = n.as_u64() {
                serde_yaml::Value::Number(u.into())
            } else if let Some(f) = n.as_f64() {
                serde_yaml::Value::Number(serde_yaml::Number::from(f))
            } else {
                serde_yaml::Value::Null
            }
        }
        Value::String(s) => serde_yaml::Value::String(s.clone()),
        Value::Array(a) => serde_yaml::Value::Sequence(a.iter().map(json_to_yaml).collect()),
        Value::Object(o) => {
            let mut m = serde_yaml::Mapping::new();
            for (k, val) in o {
                m.insert(serde_yaml::Value::String(k.clone()), json_to_yaml(val));
            }
            serde_yaml::Value::Mapping(m)
        }
    }
}

// ------------------------------------------------------------------ freeze

/// One file of a cell, as the freeze law sees it.
#[derive(Debug, Clone)]
pub struct FileRec {
    /// Path relative to the cell dir, `/`-joined.
    pub path: String,
    /// Raw relative path bytes (the freeze hashes these,
    /// so non-ASCII names — mojo's `main.🔥` — pin exactly).
    pub path_bytes: Vec<u8>,
    pub sha256: String,
    pub size: u64,
}

/// The freeze of a file manifest: SHA-256 over sorted
/// `path \0 sha256` lines. This is the one definition used
/// for live trees and for documents alike, so a document
/// validates against the same hash the tree pins.
pub fn freeze_of_manifest(files: &[(Vec<u8>, String)]) -> String {
    let mut sorted: Vec<&(Vec<u8>, String)> = files.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let mut acc: Vec<u8> = Vec::new();
    for (path, sha) in sorted {
        acc.extend_from_slice(path);
        acc.push(0);
        acc.extend_from_slice(sha.as_bytes());
        acc.push(b'\n');
    }
    render::sha256_hex(&acc)
}

/// Walk a cell directory into its file manifest. `.git`
/// directories are skipped (they are checkout machinery,
/// not cell content). Symlinks pin their target path
/// string: retargeting a link changes the freeze.
pub fn cell_files(cell_dir: &Path) -> WnrResult<Vec<FileRec>> {
    let mut out = Vec::new();
    walk_cell(cell_dir, cell_dir, &mut out)?;
    out.sort_by(|a, b| a.path_bytes.cmp(&b.path_bytes));
    Ok(out)
}

fn walk_cell(base: &Path, dir: &Path, out: &mut Vec<FileRec>) -> WnrResult<()> {
    let mut entries: Vec<PathBuf> = Vec::new();
    for e in fs::read_dir(dir)? {
        entries.push(e?.path());
    }
    entries.sort();
    for path in entries {
        let ft = fs::symlink_metadata(&path)?.file_type();
        if ft.is_dir() {
            if path.file_name().is_some_and(|n| n == ".git") {
                continue;
            }
            walk_cell(base, &path, out)?;
        } else {
            #[cfg(unix)]
            let rel_bytes = {
                use std::os::unix::ffi::OsStrExt;
                path.strip_prefix(base)
                    .expect("walk stays under base")
                    .as_os_str()
                    .as_bytes()
                    .to_vec()
            };
            #[cfg(not(unix))]
            let rel_bytes = path
                .strip_prefix(base)
                .expect("walk stays under base")
                .to_string_lossy()
                .replace('\\', "/")
                .into_bytes();
            let rel = String::from_utf8_lossy(&rel_bytes).replace('\\', "/");
            if ft.is_symlink() {
                let target = fs::read_link(&path)?;
                #[cfg(unix)]
                let tbytes = {
                    use std::os::unix::ffi::OsStrExt;
                    target.as_os_str().as_bytes().to_vec()
                };
                #[cfg(not(unix))]
                let tbytes = target.to_string_lossy().into_bytes();
                let mut content = b"link:".to_vec();
                content.extend_from_slice(&tbytes);
                out.push(FileRec {
                    path: rel,
                    path_bytes: rel_bytes,
                    sha256: render::sha256_hex(&content),
                    size: tbytes.len() as u64,
                });
            } else if ft.is_file() {
                let bytes = fs::read(&path)?;
                out.push(FileRec {
                    size: bytes.len() as u64,
                    path: rel,
                    path_bytes: rel_bytes,
                    sha256: render::sha256_hex(&bytes),
                });
            } else {
                return Err(WnrError::invalid(format!(
                    "cell contains a non-regular file: {}",
                    path.display()
                )));
            }
        }
    }
    Ok(())
}

/// The live freeze of a cell directory.
pub fn freeze_of_cell(cell_dir: &Path) -> WnrResult<String> {
    let files = cell_files(cell_dir)?;
    let pairs: Vec<(Vec<u8>, String)> = files
        .iter()
        .map(|f| (f.path_bytes.clone(), f.sha256.clone()))
        .collect();
    Ok(freeze_of_manifest(&pairs))
}

/// The family a cell path belongs to, when the manifest
/// does not state one explicitly. Pinned into the manifest
/// by the 2026-12-08 migration; derivation remains as the
/// load-time default for un-migrated entries.
pub fn derive_family(id: &str) -> &'static str {
    let name = id.rsplit('/').next().unwrap_or(id);
    match name {
        "witness-ledger" | "sfw-media-presets" => "harness",
        "vrm-census" => "instrument",
        _ if name.ends_with("-template")
            || matches!(
                name,
                "templates"
                    | "game_templates"
                    | "pub_template"
                    | "gtemplate"
                    | "mtemplate"
                    | "qtemplate"
                    | "rtemplate"
                    | "ztemplate"
                    | "vulkan-game-env"
                    | "vulkan-vkconfig"
            ) =>
        {
            "template"
        }
        _ => "language",
    }
}

// ------------------------------------------------------------------ entries

#[derive(Debug, Clone)]
pub struct Entry {
    pub id: String,
    pub family: String,
    pub freeze: Option<String>,
    pub status: String, // "enrolled" | "pending"
    pub content_label: String,
    pub source: Option<String>,
    pub cell_ref: Option<String>,
    pub provenance: Option<Value>,
    pub pending_source: Option<String>,
}

impl Entry {
    pub fn format(&self) -> &'static str {
        CELL_FORMAT
    }

    /// The provenance a reader sees: the enrolment record
    /// for MCP-enrolled entries, the fold record
    /// (`source` + `ref`) for programme-enrolled ones.
    pub fn provenance_json(&self) -> Value {
        if let Some(p) = &self.provenance {
            return p.clone();
        }
        json!({
            "source": self.source,
            "ref": self.cell_ref,
        })
    }

    pub fn summary(&self) -> Value {
        json!({
            "id": self.id,
            "family": self.family,
            "format": self.format(),
            "sha256": self.freeze,
            "content_label": self.content_label,
            "status": self.status,
            "provenance": self.provenance_json(),
            "pending_source": self.pending_source,
        })
    }

    /// The index-view projection: identity + routing fields
    /// only (no freeze hash, no provenance). The full entry
    /// stays one `catalogue_get` away.
    pub fn index(&self) -> Value {
        json!({
            "id": self.id,
            "family": self.family,
            "format": self.format(),
            "content_label": self.content_label,
            "status": self.status,
        })
    }
}

/// Which `catalogue_list` view a caller asked for.
/// `Index` is the default everywhere (MCP tool and CLI):
/// the compact routing view. `Full` is the historical
/// summary listing, byte-for-byte unchanged.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ListView {
    Index,
    Full,
}

fn yaml_str(m: &serde_yaml::Mapping, key: &str) -> Option<String> {
    match m.get(serde_yaml::Value::String(key.to_string())) {
        Some(serde_yaml::Value::String(s)) => Some(s.clone()),
        Some(serde_yaml::Value::Number(n)) => Some(n.to_string()),
        _ => None,
    }
}

fn load_entries(root: &Path) -> WnrResult<Vec<Entry>> {
    let path = root.join(CATALOGUE_FILE);
    let text = fs::read_to_string(&path)
        .map_err(|e| WnrError::manifest(format!("cannot read {}: {e}", path.display())))?;
    let doc: serde_yaml::Value = serde_yaml::from_str(&text)
        .map_err(|e| WnrError::manifest(format!("{CATALOGUE_FILE}: {e}")))?;
    let top = doc
        .as_mapping()
        .ok_or_else(|| WnrError::manifest("catalogue.yml: top level must be a mapping"))?;
    let cells = top
        .get(serde_yaml::Value::String("cells".to_string()))
        .and_then(serde_yaml::Value::as_sequence)
        .ok_or_else(|| WnrError::manifest("catalogue.yml: `cells` must be a sequence"))?;
    let mut entries: Vec<Entry> = Vec::new();
    for (i, cell) in cells.iter().enumerate() {
        let m = cell.as_mapping().ok_or_else(|| {
            WnrError::manifest(format!("catalogue.yml: entry {i} must be a mapping"))
        })?;
        let id = yaml_str(m, "path")
            .ok_or_else(|| WnrError::manifest(format!("catalogue.yml: entry {i} has no `path`")))?;
        if entries.iter().any(|e: &Entry| e.id == id) {
            return Err(WnrError::manifest(format!(
                "catalogue.yml: duplicate entry `{id}`"
            )));
        }
        let family = yaml_str(m, "family").unwrap_or_else(|| derive_family(&id).to_string());
        if !FAMILIES.contains(&family.as_str()) {
            return Err(WnrError::manifest(format!(
                "catalogue.yml: entry `{id}` has unknown family `{family}`; families are: {}",
                FAMILIES.join(", ")
            )));
        }
        let status = yaml_str(m, "status").unwrap_or_else(|| "enrolled".to_string());
        if status != "enrolled" && status != "pending" {
            return Err(WnrError::manifest(format!(
                "catalogue.yml: entry `{id}` has unknown status `{status}`"
            )));
        }
        let freeze = yaml_str(m, "freeze");
        let pending_source = yaml_str(m, "pending_source");
        if status == "enrolled" && freeze.is_none() {
            return Err(WnrError::manifest(format!(
                "catalogue.yml: enrolled entry `{id}` carries no freeze pin"
            )));
        }
        if status == "pending" && pending_source.is_none() {
            return Err(WnrError::manifest(format!(
                "catalogue.yml: pending entry `{id}` names no pending_source"
            )));
        }
        let provenance = m
            .get(serde_yaml::Value::String("provenance".to_string()))
            .map(yaml_to_json);
        entries.push(Entry {
            id,
            family,
            freeze,
            status,
            content_label: yaml_str(m, "content_label")
                .unwrap_or_else(|| CONTENT_LABEL.to_string()),
            source: yaml_str(m, "source"),
            cell_ref: yaml_str(m, "ref"),
            provenance,
            pending_source,
        });
    }
    Ok(entries)
}

// ------------------------------------------------------------------ store

pub struct Store {
    root: PathBuf,
    entries: Vec<Entry>,
}

#[derive(Debug)]
pub struct EnrolOutcome {
    pub id: String,
    pub family: String,
    pub format: &'static str,
    pub freeze_sha256: String,
    pub fulfilled_pending: bool,
}

impl Store {
    pub fn load(root: &Path) -> WnrResult<Store> {
        Ok(Store {
            root: root.to_path_buf(),
            entries: load_entries(root)?,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn get_entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    fn require_entry(&self, id: &str) -> WnrResult<&Entry> {
        self.get_entry(id)
            .ok_or_else(|| WnrError::not_found(format!("no catalogue entry with id `{id}`")))
    }

    fn cell_dir(&self, entry: &Entry) -> PathBuf {
        self.root.join(&entry.id)
    }

    /// `catalogue_list`: the index view by default, the
    /// full summaries under `ListView::Full`; optionally
    /// family-filtered.
    pub fn list(&self, family: Option<&str>, view: ListView) -> WnrResult<Value> {
        if let Some(f) = family {
            if !FAMILIES.contains(&f) {
                return Err(WnrError::field(format!(
                    "unknown family `{f}`; families are: {}",
                    FAMILIES.join(", ")
                )));
            }
        }
        let filtered = self
            .entries
            .iter()
            .filter(|e| family.is_none_or(|f| e.family == f));
        match view {
            ListView::Full => {
                let entries: Vec<Value> = filtered.map(Entry::summary).collect();
                Ok(json!({"count": entries.len(), "entries": entries}))
            }
            ListView::Index => {
                let entries: Vec<Value> = filtered.map(Entry::index).collect();
                Ok(json!({"count": entries.len(), "mode": "index", "entries": entries}))
            }
        }
    }

    /// Fetch one entry's document, freeze-verified against
    /// the manifest pin. Pending → `WNR-PENDING`;
    /// tampered → `WNR-FREEZE`.
    pub fn get_document(&self, id: &str) -> WnrResult<(Entry, Value)> {
        let entry = self.require_entry(id)?.clone();
        if entry.status == "pending" {
            return Err(WnrError::pending(format!(
                "entry `{id}` is a pending slot; its named source is {} — enrolment fulfils it",
                entry.pending_source.as_deref().unwrap_or("(unnamed)")
            )));
        }
        let pin = entry.freeze.clone().ok_or_else(|| {
            WnrError::manifest(format!("enrolled entry `{id}` carries no freeze pin"))
        })?;
        let cell_dir = self.cell_dir(&entry);
        if !cell_dir.is_dir() {
            return Err(WnrError::manifest(format!(
                "catalogued cell `{id}` is missing from the tree at {}",
                cell_dir.display()
            )));
        }
        let files = cell_files(&cell_dir)?;
        let pairs: Vec<(Vec<u8>, String)> = files
            .iter()
            .map(|f| (f.path_bytes.clone(), f.sha256.clone()))
            .collect();
        let live = freeze_of_manifest(&pairs);
        if live != pin {
            return Err(WnrError::freeze(format!(
                "entry `{id}`: live tree freezes to {live}, manifest pins {pin} — the cell has changed since enrolment"
            )));
        }
        let cfg_text = fs::read_to_string(cell_dir.join(config::CONFIG_NAME))
            .map_err(|e| WnrError::io(format!("cannot read wannier.yml of `{id}`: {e}")))?;
        let cfg_doc: serde_yaml::Value = serde_yaml::from_str(&cfg_text)
            .map_err(|e| WnrError::invalid(format!("wannier.yml of `{id}`: {e}")))?;
        let files_json: Vec<Value> = files
            .iter()
            .map(|f| json!({"path": f.path, "sha256": f.sha256, "size": f.size}))
            .collect();
        let document = json!({
            "format": CELL_FORMAT,
            "id": entry.id,
            "version": 1,
            "family": entry.family,
            "content_label": entry.content_label,
            "provenance": entry.provenance_json(),
            "sha256": pin,
            "wannier_yml": yaml_to_json(&cfg_doc),
            "files": files_json,
        });
        Ok((entry, document))
    }

    /// `template_validate` over an enrolled id.
    pub fn validate_by_id(&self, id: &str) -> WnrResult<Value> {
        let (entry, document) = self.get_document(id)?;
        let (_, format, family, _) = validate_document(&document)?;
        Ok(json!({
            "id": entry.id,
            "format": format,
            "family": family,
            "freeze_sha256": entry.freeze,
            "valid": true,
        }))
    }

    /// `template_resolve`: bind an enrolled cell to an
    /// answers document (plus an optional assignment
    /// overlay) and render it in memory. Pure and
    /// deterministic: the same cell + answers resolve to
    /// the same `resolved-scaffold/1` freeze, byte for byte.
    pub fn resolve(
        &self,
        id: &str,
        answers: &Map<String, Value>,
        assignment: &Map<String, Value>,
    ) -> WnrResult<Value> {
        let (entry, _) = self.get_document(id)?;
        if entry.family == "instrument" {
            return Err(WnrError::resolve_unsupported(format!(
                "entry `{id}` is family `instrument`; resolve binds the renderable scaffold families (language, template, harness) — instruments resolve in their own tooling"
            )));
        }
        let cell_dir = self.cell_dir(&entry);
        let cfg = config::load_config(&cell_dir)?;
        config::check_min_version(&cfg)?;
        let mut merged: BTreeMap<String, serde_yaml::Value> = BTreeMap::new();
        for (k, v) in answers {
            merged.insert(k.clone(), json_to_yaml(v));
        }
        for (k, v) in assignment {
            merged.insert(k.clone(), json_to_yaml(v));
        }
        let collected = crate::answers::collect(
            &cfg,
            &CollectInput {
                previous: None,
                files: vec![merged],
                data: Vec::new(),
                interactive: false,
                use_defaults_silently: true,
            },
        )?;
        let rendered = render::render_cell(&cell_dir, &cfg, &collected.answers)?;
        let files_json: Vec<Value> = rendered
            .iter()
            .map(|f| {
                json!({
                    "path": f.path,
                    "sha256": render::sha256_hex(&f.bytes),
                    "exec": f.exec,
                })
            })
            .collect();
        Ok(json!({
            "format": RESOLVED_FORMAT,
            "id": entry.id,
            "version": 1,
            "cell_sha256": entry.freeze,
            "freeze_sha256": render::tree_hash(&rendered),
            "files": files_json,
        }))
    }

    /// The whole-catalogue census: every enrolled entry's
    /// live freeze recomputed against its pin. Enrolment
    /// runs this before it commits, and rolls back if it
    /// fails for any entry, old or new.
    pub fn census(&self) -> WnrResult<()> {
        for entry in &self.entries {
            if entry.status != "enrolled" {
                continue;
            }
            let cell_dir = self.cell_dir(entry);
            let live = freeze_of_cell(&cell_dir)?;
            let pin = entry.freeze.as_deref().unwrap_or("");
            if live != pin {
                return Err(WnrError::freeze(format!(
                    "census: entry `{}` freezes to {live}, manifest pins {pin}",
                    entry.id
                )));
            }
        }
        Ok(())
    }

    /// `template_enrol`: governed enrolment. The document
    /// must describe a cell already present in the tree,
    /// byte for byte (its freeze must equal the live
    /// freeze); provenance must be manifest-grade; the
    /// Bloch label must be the SFW side's own. The whole
    /// catalogue census re-runs before the manifest write
    /// commits; on any failure the manifest is restored
    /// untouched (rollback).
    pub fn enrol(
        &mut self,
        document: &Value,
        content_label: &str,
        provenance: &Value,
    ) -> WnrResult<EnrolOutcome> {
        if content_label != CONTENT_LABEL {
            return Err(WnrError::label(format!(
                "wannier is the SFW registry; content label `{content_label}` is refused — NSFW catalogue content enrols in boudoir, never here"
            )));
        }
        let prov = provenance
            .as_object()
            .ok_or_else(|| WnrError::provenance("provenance must be an object".to_string()))?;
        for field in ["source_workflow", "record", "date"] {
            match prov.get(field).and_then(Value::as_str) {
                Some(s) if !s.trim().is_empty() => {}
                _ => {
                    return Err(WnrError::provenance(format!(
                        "provenance field `{field}` is missing or empty; enrolment requires manifest-grade provenance (source_workflow, record, date)"
                    )));
                }
            }
        }
        let (id, _format, family, freeze) = validate_document(document)?;
        let mut fulfilled_pending = false;
        if let Some(existing) = self.get_entry(&id) {
            if existing.status == "enrolled" {
                return Err(WnrError::duplicate(format!(
                    "entry `{id}` is already enrolled"
                )));
            }
            if existing.family != family {
                return Err(WnrError::duplicate(format!(
                    "pending slot `{id}` is family `{}`, document is family `{family}` — a slot is fulfilled only by its own family",
                    existing.family
                )));
            }
            fulfilled_pending = true;
        }
        let cell_dir = self.root.join(&id);
        if !cell_dir.is_dir() {
            return Err(WnrError::not_found(format!(
                "document id `{id}` names no cell in the tree at {}",
                cell_dir.display()
            )));
        }
        let live = freeze_of_cell(&cell_dir)?;
        if live != freeze {
            return Err(WnrError::freeze(format!(
                "document for `{id}` freezes to {freeze}, the live tree freezes to {live} — enrolment pins the tree as it stands"
            )));
        }
        let git_ref = std::process::Command::new("git")
            .args(["-C", &self.root.to_string_lossy(), "rev-parse", "HEAD"])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "working-tree".to_string());
        let new_entry = Entry {
            id: id.clone(),
            family: family.clone(),
            freeze: Some(freeze.clone()),
            status: "enrolled".to_string(),
            content_label: content_label.to_string(),
            source: None,
            cell_ref: Some(git_ref),
            provenance: Some(provenance.clone()),
            pending_source: None,
        };
        // Commit path: rewrite the manifest, reload, census.
        // Any failure restores the original bytes.
        let manifest_path = self.root.join(CATALOGUE_FILE);
        let original = fs::read(&manifest_path)?;
        let new_text = rewrite_manifest(&String::from_utf8_lossy(&original), &new_entry);
        fs::write(&manifest_path, &new_text)?;
        let outcome = (|| -> WnrResult<()> {
            self.entries = load_entries(&self.root)?;
            self.census().map(|_| ())
        })();
        if let Err(e) = outcome {
            let _ = fs::write(&manifest_path, &original);
            self.entries = load_entries(&self.root).unwrap_or_default();
            return Err(e);
        }
        Ok(EnrolOutcome {
            id,
            family,
            format: CELL_FORMAT,
            freeze_sha256: freeze,
            fulfilled_pending,
        })
    }
}

// ------------------------------------------------------------------ documents

/// Validate a `wannier-cell/1` document, field-strict:
/// unknown fields refuse, the file manifest must be
/// canonical (sorted, unique), and the claimed freeze
/// must recompute from the manifest itself. Returns
/// (id, format, family, freeze).
pub fn validate_document(document: &Value) -> WnrResult<(String, String, String, String)> {
    let obj = document
        .as_object()
        .ok_or_else(|| WnrError::field("document must be a JSON object".to_string()))?;
    const FIELDS: [&str; 9] = [
        "format",
        "id",
        "version",
        "family",
        "content_label",
        "provenance",
        "sha256",
        "wannier_yml",
        "files",
    ];
    for key in obj.keys() {
        if !FIELDS.contains(&key.as_str()) {
            return Err(WnrError::field(format!(
                "unknown field `{key}` in wannier-cell/1 document"
            )));
        }
    }
    for key in FIELDS {
        if !obj.contains_key(key) {
            return Err(WnrError::field(format!(
                "missing field `{key}` in wannier-cell/1 document"
            )));
        }
    }
    let format = obj["format"]
        .as_str()
        .ok_or_else(|| WnrError::field("field `format` must be a string".to_string()))?;
    if format != CELL_FORMAT {
        return Err(WnrError::format(format!(
            "format `{format}` is not served by this registry; the cell format is {CELL_FORMAT}"
        )));
    }
    let id = obj["id"]
        .as_str()
        .ok_or_else(|| WnrError::field("field `id` must be a string".to_string()))?
        .to_string();
    if !id.starts_with("cells/") || id.split('/').any(|c| c == ".." || c.is_empty()) {
        return Err(WnrError::field(format!(
            "id `{id}` is not a cell path (cells/<name>, no empty or `..` components)"
        )));
    }
    let version = obj["version"]
        .as_u64()
        .ok_or_else(|| WnrError::field("field `version` must be an integer >= 1".to_string()))?;
    if version < 1 {
        return Err(WnrError::field(
            "field `version` must be an integer >= 1".to_string(),
        ));
    }
    let family = obj["family"]
        .as_str()
        .ok_or_else(|| WnrError::field("field `family` must be a string".to_string()))?
        .to_string();
    if !FAMILIES.contains(&family.as_str()) {
        return Err(WnrError::field(format!(
            "unknown family `{family}`; families are: {}",
            FAMILIES.join(", ")
        )));
    }
    let label = obj["content_label"]
        .as_str()
        .ok_or_else(|| WnrError::field("field `content_label` must be a string".to_string()))?;
    if label != CONTENT_LABEL {
        return Err(WnrError::label(format!(
            "document label `{label}` is not admissible in the SFW registry"
        )));
    }
    if !obj["provenance"].is_object() {
        return Err(WnrError::field(
            "field `provenance` must be an object".to_string(),
        ));
    }
    let claimed = obj["sha256"]
        .as_str()
        .ok_or_else(|| WnrError::field("field `sha256` must be a string".to_string()))?;
    if claimed.len() != 64 || !claimed.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(WnrError::field(
            "field `sha256` must be 64 hex characters".to_string(),
        ));
    }
    let files = obj["files"]
        .as_array()
        .ok_or_else(|| WnrError::field("field `files` must be an array".to_string()))?;
    let mut pairs: Vec<(Vec<u8>, String)> = Vec::new();
    let mut prev: Option<String> = None;
    for (i, f) in files.iter().enumerate() {
        let fo = f
            .as_object()
            .ok_or_else(|| WnrError::field(format!("files[{i}] must be an object")))?;
        for key in fo.keys() {
            if !["path", "sha256", "size"].contains(&key.as_str()) {
                return Err(WnrError::field(format!(
                    "unknown field `{key}` in files[{i}]"
                )));
            }
        }
        let p = fo
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| WnrError::field(format!("files[{i}].path must be a string")))?;
        if p.starts_with('/') || p.split('/').any(|c| c == ".." || c.is_empty()) {
            return Err(WnrError::field(format!(
                "files[{i}].path `{p}` is not a clean relative path"
            )));
        }
        if let Some(prev) = &prev {
            if p <= prev.as_str() {
                return Err(WnrError::field(format!(
                    "files must be sorted by path with no duplicates (files[{i}] `{p}` follows `{prev}`)"
                )));
            }
        }
        prev = Some(p.to_string());
        let sha = fo
            .get("sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| WnrError::field(format!("files[{i}].sha256 must be a string")))?;
        if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(WnrError::field(format!(
                "files[{i}].sha256 must be 64 hex characters"
            )));
        }
        if fo.get("size").and_then(Value::as_u64).is_none() {
            return Err(WnrError::field(format!(
                "files[{i}].size must be a non-negative integer"
            )));
        }
        pairs.push((p.as_bytes().to_vec(), sha.to_string()));
    }
    let recomputed = freeze_of_manifest(&pairs);
    if recomputed != claimed {
        return Err(WnrError::freeze(format!(
            "document claims freeze {claimed}, its file manifest recomputes to {recomputed}"
        )));
    }
    // The embedded wannier.yml must parse under the
    // scaffolder's own config law.
    let cfg_yaml = json_to_yaml(&obj["wannier_yml"]);
    config::parse_config(&cfg_yaml).map_err(|e| {
        WnrError::invalid(format!(
            "document wannier_yml does not parse: {}",
            e.message
        ))
    })?;
    Ok((id, format.to_string(), family, claimed.to_string()))
}

// ------------------------------------------------------------------ manifest writing

/// Render one entry block in the manifest's house style
/// (two-space list indent, four-space keys).
fn render_block(entry: &Entry) -> String {
    let mut s = String::new();
    s.push_str(&format!("  - path: {}\n", entry.id));
    if let Some(r) = &entry.cell_ref {
        s.push_str(&format!("    ref: {r}\n"));
    }
    if let Some(src) = &entry.source {
        s.push_str(&format!("    source: {}\n", yaml_scalar(src)));
    }
    if let Some(f) = &entry.freeze {
        s.push_str(&format!("    freeze: {f}\n"));
    }
    s.push_str(&format!("    family: {}\n", entry.family));
    if entry.status != "enrolled" {
        s.push_str(&format!("    status: {}\n", entry.status));
    }
    if let Some(ps) = &entry.pending_source {
        s.push_str(&format!("    pending_source: {}\n", yaml_scalar(ps)));
    }
    if let Some(p) = &entry.provenance {
        s.push_str("    provenance:\n");
        if let Some(obj) = p.as_object() {
            let mut keys: Vec<&String> = obj.keys().collect();
            keys.sort();
            for k in keys {
                if let Some(v) = obj[k].as_str() {
                    s.push_str(&format!("      {k}: {}\n", yaml_scalar(v)));
                }
            }
        }
    }
    s
}

/// Single-quote a YAML scalar when it is not plainly safe.
fn yaml_scalar(s: &str) -> String {
    let plain = !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._/@:+- ".contains(c))
        && !s.starts_with(' ')
        && !s.ends_with(' ');
    if plain {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "''"))
    }
}

/// Replace the block of `entry.id` in the manifest text,
/// or append it when the id is new. Every other byte of
/// the manifest is preserved.
fn rewrite_manifest(text: &str, entry: &Entry) -> String {
    let block = render_block(entry);
    let lines: Vec<&str> = text.lines().collect();
    let mut start: Option<usize> = None;
    let mut end: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some(rest) = line.strip_prefix("  - path: ") {
            if start.is_some() && end.is_none() {
                end = Some(i);
                break;
            }
            if rest.trim() == entry.id {
                start = Some(i);
            }
        }
    }
    match (start, end) {
        (Some(s), Some(e)) => {
            let mut out = String::new();
            for (i, line) in lines.iter().enumerate() {
                if i == s {
                    out.push_str(&block);
                }
                if i >= s && i < e {
                    continue;
                }
                out.push_str(line);
                out.push('\n');
            }
            out
        }
        (Some(s), None) => {
            let mut out = String::new();
            for (i, line) in lines.iter().enumerate() {
                if i == s {
                    out.push_str(&block);
                }
                if i >= s {
                    continue;
                }
                out.push_str(line);
                out.push('\n');
            }
            out
        }
        _ => {
            let mut out = text.to_string();
            if !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str(&block);
            out
        }
    }
}

/// The server config file, read under the flag/env overrides:
/// `$XDG_CONFIG_HOME/wannier/wannier.toml` (env-first, `~/.config`
/// fallback). Only the behaviour settings live here; the catalogue
/// itself is a data store and stays where it is.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ServerConfig {
    /// Catalogue root (the directory carrying `catalogue.yml`).
    catalogue_root: Option<String>,
}

/// The default server-config path for the given homes (pure, for
/// tests): `<config-home>/wannier/wannier.toml`, where the config
/// home is `$XDG_CONFIG_HOME` when set and non-empty, else
/// `$HOME/.config`.
fn server_config_path(xdg: Option<&str>, home: Option<&str>) -> PathBuf {
    let base = match xdg {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => match home {
            Some(home) => PathBuf::from(home).join(".config"),
            None => PathBuf::from(".config"),
        },
    };
    base.join("wannier").join("wannier.toml")
}

/// Load the server config at `path`. A missing file is not an
/// error (no settings); a file that exists but does not parse, or
/// carries an unknown key, refuses — configuration is never
/// guessed at.
fn load_server_config(path: &Path) -> WnrResult<ServerConfig> {
    if !path.is_file() {
        return Ok(ServerConfig::default());
    }
    let text = std::fs::read_to_string(path)?;
    toml::from_str(&text).map_err(|e| {
        WnrError::invalid(format!(
            "server config {} does not parse: {e}",
            path.display()
        ))
    })
}

/// The `catalogue_root` named by the default server config file,
/// when one is set.
fn config_catalogue_root() -> WnrResult<Option<PathBuf>> {
    let xdg = std::env::var("XDG_CONFIG_HOME").ok();
    let home = std::env::var("HOME").ok();
    let path = server_config_path(xdg.as_deref(), home.as_deref());
    Ok(load_server_config(&path)?.catalogue_root.map(PathBuf::from))
}

/// Resolve the catalogue root: explicit flag, else
/// `$WANNIER_ROOT`, else the `catalogue_root` of the server config
/// file at `$XDG_CONFIG_HOME/wannier/wannier.toml`, else the
/// nearest ancestor of the working directory carrying
/// `catalogue.yml`.
pub fn find_root(explicit: Option<&Path>) -> WnrResult<PathBuf> {
    if let Some(p) = explicit {
        return Ok(p.to_path_buf());
    }
    if let Ok(env) = std::env::var("WANNIER_ROOT") {
        if !env.is_empty() {
            return Ok(PathBuf::from(env));
        }
    }
    if let Some(root) = config_catalogue_root()? {
        return Ok(root);
    }
    let mut dir = std::env::current_dir()?;
    loop {
        if dir.join(CATALOGUE_FILE).is_file() {
            return Ok(dir);
        }
        if !dir.pop() {
            return Err(WnrError::io(
                "no catalogue.yml in this directory or any ancestor — pass --root or set WANNIER_ROOT",
            ));
        }
    }
}
