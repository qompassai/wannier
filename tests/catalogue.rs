//! Catalogue-core gates: half validation (the five
//! operations doing their documented work), half
//! adversarial (tamper, thin provenance, Bloch label,
//! duplicate, rollback). Fixtures are real cell trees in
//! tempdirs; the repo's own catalogue is verified by
//! `real_catalogue_pins_match`.

use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;
use wannier::catalogue::{cell_files, freeze_of_manifest, validate_document, ListView, Store};
use wannier::error::WnrError;

// ------------------------------------------------------------ fixtures

const DEMO_YML: &str = "questions:\n  name:\n    type: str\n    default: world\n";
const STRICT_YML: &str =
    "questions:\n  name:\n    type: str\n    help: no default — an answer is required\n";
const TOOL_YML: &str = "questions: {}\n";

fn write_cell(root: &Path, name: &str, yml: &str, files: &[(&str, &str)]) {
    let dir = root.join("cells").join(name);
    fs::create_dir_all(dir.join("template")).unwrap();
    fs::write(dir.join("wannier.yml"), yml).unwrap();
    fs::write(dir.join("README.md"), format!("# {name}\n")).unwrap();
    for (rel, content) in files {
        let p = dir.join("template").join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, content).unwrap();
    }
}

fn pin(root: &Path, id: &str) -> String {
    let files = cell_files(&root.join(id)).unwrap();
    let pairs: Vec<(Vec<u8>, String)> = files
        .iter()
        .map(|f| (f.path_bytes.clone(), f.sha256.clone()))
        .collect();
    freeze_of_manifest(&pairs)
}

fn entry_line(root: &Path, id: &str, family: &str) -> String {
    format!(
        "  - path: {id}\n    ref: fixture\n    source: fixture/test\n    family: {family}\n    freeze: {}\n",
        pin(root, id)
    )
}

/// A root with three enrolled cells (language, harness,
/// instrument) and one pending slot.
fn fixture() -> (TempDir, PathBuf) {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();
    write_cell(
        &root,
        "demo-lang",
        DEMO_YML,
        &[("hello.txt.jinja", "hello {{ name }}\n")],
    );
    write_cell(&root, "demo-harness", DEMO_YML, &[("note.txt", "static\n")]);
    write_cell(
        &root,
        "demo-tool",
        TOOL_YML,
        &[("run.py", "print('tool')\n")],
    );
    let mut manifest = String::from("# fixture catalogue\ncells:\n");
    manifest.push_str(&entry_line(&root, "cells/demo-lang", "language"));
    manifest.push_str(&entry_line(&root, "cells/demo-harness", "harness"));
    manifest.push_str(&entry_line(&root, "cells/demo-tool", "instrument"));
    manifest.push_str(
        "  - path: cells/demo-pending\n    family: language\n    status: pending\n    pending_source: fixture/workflow-that-has-not-landed\n",
    );
    fs::write(root.join("catalogue.yml"), manifest).unwrap();
    (tmp, root)
}

fn document_for(root: &Path, id: &str, family: &str) -> Value {
    let files = cell_files(&root.join(id)).unwrap();
    let pairs: Vec<(Vec<u8>, String)> = files
        .iter()
        .map(|f| (f.path_bytes.clone(), f.sha256.clone()))
        .collect();
    let cfg_text = fs::read_to_string(root.join(id).join("wannier.yml")).unwrap();
    let cfg_doc: serde_yaml::Value = serde_yaml::from_str(&cfg_text).unwrap();
    json!({
        "format": "wannier-cell/1",
        "id": id,
        "version": 1,
        "family": family,
        "content_label": "sfw",
        "provenance": {"source": "fixture/test", "ref": "fixture"},
        "sha256": freeze_of_manifest(&pairs),
        "wannier_yml": wannier::catalogue::yaml_to_json(&cfg_doc),
        "files": files.iter().map(|f| json!({
            "path": f.path, "sha256": f.sha256, "size": f.size
        })).collect::<Vec<_>>(),
    })
}

fn good_provenance() -> Value {
    json!({
        "source_workflow": "fixture enrolment test",
        "record": "tests/catalogue.rs",
        "date": "2026-12-08",
    })
}

fn code(err: &WnrError) -> &'static str {
    err.code
}

// ------------------------------------------------------------ validation

#[test]
fn list_and_get_round_trip() {
    let (_tmp, root) = fixture();
    let store = Store::load(&root).unwrap();
    let all = store.list(None, ListView::Full).unwrap();
    assert_eq!(all["count"], json!(4));
    assert!(all.get("mode").is_none(), "full view carries no mode key");
    // S2 (CCR study, 2026-12-08): the index view is the
    // compact routing projection — identity fields only,
    // and an index id resolves through get_document with
    // matching identity (negative control).
    let index = store.list(None, ListView::Index).unwrap();
    assert_eq!(index["mode"], json!("index"));
    assert_eq!(index["count"], json!(4));
    let index_entries = index["entries"].as_array().unwrap();
    for e in index_entries {
        for key in ["id", "family", "format", "content_label", "status"] {
            assert!(e.get(key).is_some(), "index entry missing {key}: {e}");
        }
        for key in ["sha256", "provenance", "pending_source"] {
            assert!(e.get(key).is_none(), "index entry carries {key}: {e}");
        }
    }
    let probe = index_entries
        .iter()
        .find(|e| e["status"] == json!("enrolled"))
        .expect("an enrolled entry in the index");
    let (got_entry, _doc) = store.get_document(probe["id"].as_str().unwrap()).unwrap();
    assert_eq!(got_entry.id, probe["id"].as_str().unwrap());
    assert_eq!(got_entry.family, probe["family"].as_str().unwrap());
    let langs = store.list(Some("language"), ListView::Full).unwrap();
    assert_eq!(langs["count"], json!(2)); // demo-lang + the pending slot
    let (entry, doc) = store.get_document("cells/demo-lang").unwrap();
    assert_eq!(entry.family, "language");
    assert_eq!(doc["format"], json!("wannier-cell/1"));
    assert_eq!(doc["sha256"], json!(pin(&root, "cells/demo-lang")));
    let validated = store.validate_by_id("cells/demo-lang").unwrap();
    assert_eq!(validated["valid"], json!(true));
    let (id, format, family, freeze) = validate_document(&doc).unwrap();
    assert_eq!(id, "cells/demo-lang");
    assert_eq!(format, "wannier-cell/1");
    assert_eq!(family, "language");
    assert_eq!(freeze, pin(&root, "cells/demo-lang"));
}

#[test]
fn resolve_renders_deterministically() {
    let (_tmp, root) = fixture();
    let store = Store::load(&root).unwrap();
    let empty = Map::new();
    let plan = store.resolve("cells/demo-lang", &empty, &empty).unwrap();
    assert_eq!(plan["format"], json!("resolved-scaffold/1"));
    assert_eq!(plan["files"][0]["path"], json!("hello.txt"));
    assert_eq!(
        plan["files"][0]["sha256"],
        json!(wannier::render::sha256_hex(b"hello world\n"))
    );
    // Twin-run: identical plan freeze.
    let again = store.resolve("cells/demo-lang", &empty, &empty).unwrap();
    assert_eq!(plan["freeze_sha256"], again["freeze_sha256"]);
    // Assignment overlays answers.
    let mut answers = Map::new();
    answers.insert("name".to_string(), json!("catalogue"));
    let mut assignment = Map::new();
    assignment.insert("name".to_string(), json!("mcp"));
    let over = store
        .resolve("cells/demo-lang", &answers, &assignment)
        .unwrap();
    assert_eq!(
        over["files"][0]["sha256"],
        json!(wannier::render::sha256_hex(b"hello mcp\n"))
    );
    assert_ne!(plan["freeze_sha256"], over["freeze_sha256"]);
}

#[test]
fn enrol_fresh_and_fulfil_pending() {
    let (_tmp, root) = fixture();
    write_cell(&root, "demo-new", DEMO_YML, &[("a.txt", "a\n")]);
    write_cell(&root, "demo-pending", DEMO_YML, &[("p.txt", "p\n")]);
    let mut store = Store::load(&root).unwrap();
    let outcome = store
        .enrol(
            &document_for(&root, "cells/demo-new", "language"),
            "sfw",
            &good_provenance(),
        )
        .unwrap();
    assert!(!outcome.fulfilled_pending);
    let outcome = store
        .enrol(
            &document_for(&root, "cells/demo-pending", "language"),
            "sfw",
            &good_provenance(),
        )
        .unwrap();
    assert!(outcome.fulfilled_pending);
    // Both read back freeze-verified, and a fresh load sees them.
    store.get_document("cells/demo-new").unwrap();
    store.get_document("cells/demo-pending").unwrap();
    let reloaded = Store::load(&root).unwrap();
    assert_eq!(
        reloaded.list(None, ListView::Full).unwrap()["count"],
        json!(5)
    );
    reloaded.census().unwrap();
}

// ------------------------------------------------------------ adversarial

#[test]
fn tampered_cell_refuses_freeze() {
    let (_tmp, root) = fixture();
    let store = Store::load(&root).unwrap();
    fs::write(
        root.join("cells/demo-lang/template/hello.txt.jinja"),
        "hello {{ name }} — tampered\n",
    )
    .unwrap();
    let err = store.get_document("cells/demo-lang").unwrap_err();
    assert_eq!(code(&err), "WNR-FREEZE");
}

#[test]
fn pending_refuses_by_name() {
    let (_tmp, root) = fixture();
    let store = Store::load(&root).unwrap();
    let err = store.get_document("cells/demo-pending").unwrap_err();
    assert_eq!(code(&err), "WNR-PENDING");
    let err = store.get_document("cells/nope").unwrap_err();
    assert_eq!(code(&err), "WNR-NOTFOUND");
}

#[test]
fn resolve_instrument_refuses_by_name() {
    let (_tmp, root) = fixture();
    let store = Store::load(&root).unwrap();
    let err = store
        .resolve("cells/demo-tool", &Map::new(), &Map::new())
        .unwrap_err();
    assert_eq!(code(&err), "WNR-RESOLVE-UNSUPPORTED");
}

#[test]
fn resolve_missing_answers_refuses() {
    let (_tmp, root) = fixture();
    // Re-pin a strict cell (question without a default).
    write_cell(
        &root,
        "demo-strict",
        STRICT_YML,
        &[("s.txt.jinja", "{{ name }}\n")],
    );
    let mut manifest = fs::read_to_string(root.join("catalogue.yml")).unwrap();
    manifest.push_str(&entry_line(&root, "cells/demo-strict", "language"));
    fs::write(root.join("catalogue.yml"), manifest).unwrap();
    let store = Store::load(&root).unwrap();
    let err = store
        .resolve("cells/demo-strict", &Map::new(), &Map::new())
        .unwrap_err();
    assert_eq!(code(&err), "WNR-ANSWERS");
}

#[test]
fn enrol_refuses_label_provenance_duplicate() {
    let (_tmp, root) = fixture();
    write_cell(&root, "demo-new", DEMO_YML, &[("a.txt", "a\n")]);
    let doc = document_for(&root, "cells/demo-new", "language");
    let mut store = Store::load(&root).unwrap();
    // Bloch: an NSFW label never enrols on the SFW side.
    let err = store.enrol(&doc, "nsfw", &good_provenance()).unwrap_err();
    assert_eq!(code(&err), "WNR-LABEL");
    // Thin provenance refuses, naming the missing field.
    let thin = json!({"source_workflow": "x", "record": "y"});
    let err = store.enrol(&doc, "sfw", &thin).unwrap_err();
    assert_eq!(code(&err), "WNR-PROVENANCE");
    // Duplicate refuses.
    let enrolled = document_for(&root, "cells/demo-lang", "language");
    let err = store
        .enrol(&enrolled, "sfw", &good_provenance())
        .unwrap_err();
    assert_eq!(code(&err), "WNR-DUPLICATE");
    // None of the refusals wrote anything.
    let reloaded = Store::load(&root).unwrap();
    assert_eq!(
        reloaded.list(None, ListView::Full).unwrap()["count"],
        json!(4)
    );
}

#[test]
fn enrol_rolls_back_when_census_trips() {
    let (_tmp, root) = fixture();
    write_cell(&root, "demo-new", DEMO_YML, &[("a.txt", "a\n")]);
    let doc = document_for(&root, "cells/demo-new", "language");
    let before = fs::read(root.join("catalogue.yml")).unwrap();
    // Tamper an already-enrolled cell: the enrolment
    // census must trip and the manifest must be restored.
    fs::write(
        root.join("cells/demo-harness/template/note.txt"),
        "tampered\n",
    )
    .unwrap();
    let mut store = Store::load(&root).unwrap();
    let err = store.enrol(&doc, "sfw", &good_provenance()).unwrap_err();
    assert_eq!(code(&err), "WNR-FREEZE");
    let after = fs::read(root.join("catalogue.yml")).unwrap();
    assert_eq!(
        before, after,
        "rollback restores the manifest byte for byte"
    );
}

#[test]
fn validate_document_refuses_shape_and_tamper() {
    let (_tmp, root) = fixture();
    let doc = document_for(&root, "cells/demo-lang", "language");
    // Unknown field.
    let mut bad = doc.clone();
    bad.as_object_mut()
        .unwrap()
        .insert("surprise".into(), json!(1));
    assert_eq!(code(&validate_document(&bad).unwrap_err()), "WNR-FIELD");
    // Unsorted file manifest.
    let mut bad = doc.clone();
    let mut files = bad["files"].as_array().unwrap().clone();
    files.push(json!({"path": "aaa.txt", "sha256": "0".repeat(64), "size": 1}));
    bad.as_object_mut()
        .unwrap()
        .insert("files".into(), Value::Array(files));
    assert_eq!(code(&validate_document(&bad).unwrap_err()), "WNR-FIELD");
    // A file hash that does not recompute to the claimed freeze.
    let mut bad = doc.clone();
    bad["files"][0]["sha256"] = json!("0".repeat(64));
    assert_eq!(code(&validate_document(&bad).unwrap_err()), "WNR-FREEZE");
    // A foreign format is refused by name.
    let mut bad = doc.clone();
    bad.as_object_mut()
        .unwrap()
        .insert("format".into(), json!("garment-template/1"));
    assert_eq!(code(&validate_document(&bad).unwrap_err()), "WNR-FORMAT");
}

// ------------------------------------------------------------ the real tree

/// The repo's own catalogue: every pin the 2026-12-08
/// migration wrote must verify against the live tree
/// under the Rust freeze, and the census must pass.
/// Skips when the tree is filtered (the nix package
/// build excludes cells/ from its source).
#[test]
fn real_catalogue_pins_match() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("cells").is_dir() {
        return;
    }
    let store = Store::load(&root).unwrap();
    assert_eq!(store.entries().len(), 102); // 102 entries — fw-tauri enrolment (W3 Tauri lane, 2026-12-13): 101 + 1 tauri/desktop-app cell
    store.census().unwrap();
    let listed = store.list(None, ListView::Full).unwrap();
    assert_eq!(listed["count"], json!(102)); // 102 entries — fw-tauri enrolment (W3 Tauri lane, 2026-12-13)
    // Spot-check one document end to end.
    let (_entry, doc) = store.get_document("cells/rust").unwrap();
    assert_eq!(doc["id"], json!("cells/rust"));
}
