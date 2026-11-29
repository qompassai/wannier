//! Gate tests for wannier v1 (SPEC §8): the five operations on a
//! fixture language-repo, byte-determinism, the verify positive
//! control, and the update-conflict control. Half validation, half
//! adversarial.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_wannier"))
}

fn run(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.email=test@example.com", "-c", "user.name=test"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
}

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let to = dst.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &to);
        } else {
            std::fs::copy(e.path(), to).unwrap();
        }
    }
}

/// Build the fixture language-repo: v0.1.0 tagged, then a v0.2.0 that
/// changes config.txt.jinja (adds `version=2`).
fn fixture_repo() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("lang-repo");
    let fixture_src = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixture-lang");
    copy_dir(&fixture_src, &repo);
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "fixture v1"]);
    git(&repo, &["tag", "rust/v0.1.0"]);
    let cfg = repo.join("rust/template/template/config.txt.jinja");
    std::fs::write(
        &cfg,
        "port={{ port }}\nprovider={{ ci_provider }}\nversion=2\n",
    )
    .unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "fixture v2"]);
    git(&repo, &["tag", "rust/v0.2.0"]);
    (tmp, repo)
}

fn src_arg(repo: &Path) -> String {
    format!("{}//rust/template", repo.display())
}

fn data_args() -> Vec<&'static str> {
    vec!["--data", "project_name=widget", "--data", "api_key=sekret"]
}

fn do_copy(repo: &Path, dst: &Path, extra: &[&str]) -> Output {
    let src = src_arg(repo);
    let mut args = vec!["copy", src.as_str(), dst.to_str().unwrap()];
    args.extend(data_args());
    args.extend(extra);
    run(&args)
}

fn tree_snapshot(dir: &Path) -> Vec<(String, Vec<u8>, u32)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>, u32)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let p = e.path();
            if e.file_type().unwrap().is_dir() {
                walk(base, &p, out);
            } else {
                #[cfg(unix)]
                let mode = {
                    use std::os::unix::fs::PermissionsExt;
                    std::fs::metadata(&p).unwrap().permissions().mode() & 0o777
                };
                #[cfg(not(unix))]
                let mode = 0;
                out.push((
                    p.strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                    std::fs::read(&p).unwrap(),
                    mode,
                ));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out
}

// ---------------------------------------------------------- validation

#[test]
fn copy_renders_answers_and_cues() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    let out = do_copy(&repo, &dst, &["--json"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let report: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(report["operation"], "copy");
    assert_eq!(report["publish_cues"][0], "cargo publish --dry-run");
    assert!(report["files_written"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f == "widget.md"));

    assert_eq!(
        std::fs::read_to_string(dst.join("widget.md")).unwrap(),
        "# widget\n\nhello widget\n"
    );
    assert_eq!(
        std::fs::read_to_string(dst.join("config.txt")).unwrap(),
        "port=8080\nprovider=github\nversion=2\n" // default ref = latest tag
    );
    assert!(dst.join("ci.yml").exists());
    assert_eq!(
        std::fs::read_to_string(dst.join("LICENSE")).unwrap(),
        "License: MIT\n"
    );
    assert!(!dst.join("README.md").exists(), "cell README is not output");

    let answers = std::fs::read_to_string(dst.join(".wannier-answers.yml")).unwrap();
    assert!(
        answers.contains("_commit: rust/v0.2.0 ("),
        "answers: {answers}"
    );
    assert!(
        answers.contains("_spine: '1'")
            || answers.contains("_spine: \"1\"")
            || answers.contains("_spine: 1")
    );
    assert!(
        !answers.contains("sekret"),
        "secret answer must never be recorded: {answers}"
    );
    // Canonical order: sorted keys (E-1.3).
    let i_commit = answers.find("_commit").unwrap();
    let i_greeting = answers.find("greeting").unwrap();
    let i_project = answers.find("project_name").unwrap();
    assert!(i_commit < i_greeting && i_greeting < i_project);
}

#[test]
fn determinism_byte_identical() {
    let (_tmp, repo) = fixture_repo();
    let a = _tmp.path().join("a");
    let b = _tmp.path().join("b");
    assert_eq!(do_copy(&repo, &a, &[]).status.code(), Some(0));
    assert_eq!(do_copy(&repo, &b, &[]).status.code(), Some(0));
    assert_eq!(
        tree_snapshot(&a),
        tree_snapshot(&b),
        "same template + same answers must be byte-identical (E-1.1)"
    );
}

#[test]
fn verify_clean_copy_exit0() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    assert_eq!(do_copy(&repo, &dst, &[]).status.code(), Some(0));
    let out = run(&["verify", dst.to_str().unwrap(), "--json"]);
    assert_eq!(out.status.code(), Some(0), "stdout: {}", stdout(&out));
    let report: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert!(report["drift"]
        .as_array()
        .unwrap()
        .iter()
        .all(|d| d.as_str().unwrap().ends_with(": identical")));
}

#[test]
fn check_update_cycle() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    let out = do_copy(&repo, &dst, &["--ref", "rust/v0.1.0"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let chk = run(&["check-update", dst.to_str().unwrap(), "--json"]);
    assert_eq!(chk.status.code(), Some(2));
    let report: serde_json::Value = serde_json::from_str(&stdout(&chk)).unwrap();
    assert_eq!(report["update_available"], true);
    let upd = run(&["update", dst.to_str().unwrap()]);
    assert_eq!(upd.status.code(), Some(0), "stderr: {}", stderr(&upd));
    let chk2 = run(&["check-update", dst.to_str().unwrap()]);
    assert_eq!(chk2.status.code(), Some(0));
}

#[test]
fn gap_cell_stub_and_verify() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("ios");
    let src = format!("{}//rust/templates/none/ios-app", repo.display());
    let out = run(&["copy", &src, dst.to_str().unwrap(), "--json"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let report: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(report["gap"]["entry"], "A-2");
    let mut names: Vec<String> = std::fs::read_dir(&dst)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    assert_eq!(names, vec![".wannier-answers.yml", "GAP.md"]);
    let gap = std::fs::read_to_string(dst.join("GAP.md")).unwrap();
    assert!(
        gap.contains("A-2") && gap.contains("DUNS"),
        "gap stub: {gap}"
    );
    let ver = run(&["verify", dst.to_str().unwrap()]);
    assert_eq!(ver.status.code(), Some(0), "stdout: {}", stdout(&ver));
}

#[test]
fn scaffold_sugar_base_cell() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    let out = run(&[
        "scaffold",
        "rust",
        dst.to_str().unwrap(),
        "--repo-root",
        repo.to_str().unwrap(),
        "--data",
        "project_name=widget",
        "--data",
        "api_key=sekret",
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert!(dst.join("widget.md").exists());
}

#[test]
fn skip_if_exists_preserves() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    std::fs::create_dir_all(&dst).unwrap();
    std::fs::write(dst.join("local-notes.txt"), "mine\n").unwrap();
    let out = do_copy(&repo, &dst, &["--force"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(
        std::fs::read_to_string(dst.join("local-notes.txt")).unwrap(),
        "mine\n"
    );
    assert!(dst.join("widget.md").exists());
}

#[test]
fn recopy_restores_deleted_and_discards_edits() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    assert_eq!(do_copy(&repo, &dst, &[]).status.code(), Some(0));
    std::fs::remove_file(dst.join("config.txt")).unwrap();
    std::fs::write(dst.join("widget.md"), "local rewrite\n").unwrap();
    let out = run(&["recopy", dst.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(
        std::fs::read_to_string(dst.join("config.txt")).unwrap(),
        "port=8080\nprovider=github\nversion=2\n"
    );
    assert_eq!(
        std::fs::read_to_string(dst.join("widget.md")).unwrap(),
        "# widget\n\nhello widget\n"
    );
}

// --------------------------------------------------------- adversarial

#[test]
fn verify_catches_planted_drift() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    assert_eq!(do_copy(&repo, &dst, &[]).status.code(), Some(0));
    // Positive control (E-7.4): plant a modification; verify must trip.
    let mut content = std::fs::read_to_string(dst.join("widget.md")).unwrap();
    content.push_str("tampered\n");
    std::fs::write(dst.join("widget.md"), content).unwrap();
    let out = run(&["verify", dst.to_str().unwrap(), "--json"]);
    assert_eq!(out.status.code(), Some(2), "stdout: {}", stdout(&out));
    let report: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert!(report["drift"]
        .as_array()
        .unwrap()
        .iter()
        .any(|d| d == "widget.md: modified"));
}

#[test]
fn verify_spine_missing_is_broken() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    assert_eq!(do_copy(&repo, &dst, &[]).status.code(), Some(0));
    std::fs::remove_file(dst.join("AGENTS.md")).unwrap();
    let out = run(&["verify", dst.to_str().unwrap(), "--json"]);
    assert_eq!(out.status.code(), Some(1), "stdout: {}", stdout(&out));
    let report: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert!(report["notes"].as_array().unwrap().iter().any(|n| n
        .as_str()
        .unwrap()
        .contains("spine file missing: AGENTS.md")));
}

#[test]
fn update_conflict_lands_as_rej() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    let out = do_copy(&repo, &dst, &["--ref", "rust/v0.1.0"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    // Plant a local edit in a file the template changes in v0.2.0...
    let mut cfg = std::fs::read_to_string(dst.join("config.txt")).unwrap();
    cfg.push_str("port=9999\n");
    std::fs::write(dst.join("config.txt"), cfg).unwrap();
    // ...and one in a file the template does not change.
    let mut agents = std::fs::read_to_string(dst.join("AGENTS.md")).unwrap();
    agents.push_str("local addition\n");
    std::fs::write(dst.join("AGENTS.md"), agents.clone()).unwrap();

    let upd = run(&["update", dst.to_str().unwrap(), "--json"]);
    assert_eq!(upd.status.code(), Some(3), "stdout: {}", stdout(&upd));
    let report: serde_json::Value = serde_json::from_str(&stdout(&upd)).unwrap();
    assert_eq!(report["conflicts"], serde_json::json!(["config.txt"]));
    // File left at the new render; the planted hunk is in the .rej.
    assert_eq!(
        std::fs::read_to_string(dst.join("config.txt")).unwrap(),
        "port=8080\nprovider=github\nversion=2\n"
    );
    let rej = std::fs::read_to_string(dst.join("config.txt.rej")).unwrap();
    assert!(
        rej.contains("port=9999"),
        "rej must carry the planted hunk: {rej}"
    );
    // The untouched-by-template edit survives silently.
    assert_eq!(
        std::fs::read_to_string(dst.join("AGENTS.md")).unwrap(),
        agents
    );
    let answers = std::fs::read_to_string(dst.join(".wannier-answers.yml")).unwrap();
    assert!(
        answers.contains("_commit: rust/v0.2.0 ("),
        "answers: {answers}"
    );
}

#[test]
fn path_traversal_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("evil-repo");
    let cell = repo.join("cell");
    std::fs::create_dir_all(cell.join("template")).unwrap();
    std::fs::write(
        cell.join("wannier.yml"),
        "questions:\n  evil:\n    type: str\n    default: x\n",
    )
    .unwrap();
    std::fs::write(cell.join("template/{{ evil }}.txt.jinja"), "boom\n").unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "evil"]);
    let dst = tmp.path().join("proj");
    let src = format!("{}//cell", repo.display());
    let out = run(&[
        "copy",
        &src,
        dst.to_str().unwrap(),
        "--data",
        "evil=../../escape",
    ]);
    assert_ne!(out.status.code(), Some(0), "traversal must fail");
    assert!(
        !tmp.path().join("escape.txt").exists(),
        "no file may be written outside the destination"
    );
}

#[test]
fn undefined_helper_fails_render_and_cleans_up() {
    // Planted-error control (SPEC §8): a template smuggling a
    // non-allowlisted helper (a clock call) must fail the render.
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("clock-repo");
    let cell = repo.join("cell");
    std::fs::create_dir_all(cell.join("template")).unwrap();
    std::fs::write(cell.join("wannier.yml"), "questions: {}\n").unwrap();
    std::fs::write(
        cell.join("template/stamp.txt.jinja"),
        "built at {{ now() }}\n",
    )
    .unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "clock"]);
    let dst = tmp.path().join("proj");
    let src = format!("{}//cell", repo.display());
    let out = run(&["copy", &src, dst.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(5), "stderr: {}", stderr(&out));
    assert!(!dst.exists(), "failed copy cleans up its destination");
}

#[test]
fn missing_answers_hard_error() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    // api_key has no default and is not supplied: exit 4, named.
    let out = run(&[
        "copy",
        &src_arg(&repo),
        dst.to_str().unwrap(),
        "--data",
        "project_name=widget",
    ]);
    assert_eq!(out.status.code(), Some(4), "stderr: {}", stderr(&out));
    assert!(stderr(&out).contains("api_key"), "stderr: {}", stderr(&out));
}

#[test]
fn unknown_data_key_rejected() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    let out = run(&[
        "copy",
        &src_arg(&repo),
        dst.to_str().unwrap(),
        "--data",
        "bogus=1",
        "--data",
        "api_key=sekret",
    ]);
    assert_eq!(out.status.code(), Some(4), "stderr: {}", stderr(&out));
    assert!(stderr(&out).contains("bogus"));
}

#[test]
fn update_refuses_dirty_git_tree() {
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    assert_eq!(do_copy(&repo, &dst, &[]).status.code(), Some(0));
    git(&dst, &["init", "-q", "-b", "main"]);
    git(&dst, &["add", "-A"]);
    git(&dst, &["commit", "-q", "-m", "project"]);
    std::fs::write(dst.join("widget.md"), "uncommitted\n").unwrap();
    let out = run(&["update", dst.to_str().unwrap()]);
    assert_ne!(out.status.code(), Some(0));
    assert!(
        stderr(&out).contains("git-clean"),
        "stderr: {}",
        stderr(&out)
    );
}

#[test]
fn answers_are_taken_literally_not_rerendered() {
    // B-7: a supplied answer that looks like a template is data.
    let (_tmp, repo) = fixture_repo();
    let dst = _tmp.path().join("proj");
    let out = run(&[
        "copy",
        &src_arg(&repo),
        dst.to_str().unwrap(),
        "--data",
        "project_name={{ 7*7 }}",
        "--data",
        "api_key=sekret",
    ]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let f = dst.join("{{ 7*7 }}.md");
    assert!(f.exists(), "answer must land literally as a path");
    assert_eq!(
        std::fs::read_to_string(f).unwrap(),
        "# {{ 7*7 }}\n\nhello {{ 7*7 }}\n"
    );
}
