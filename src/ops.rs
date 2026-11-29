//! The five operations (SPEC §1.5–1.6, §2 E-2/E-3/E-5/E-7).

use crate::answers::{self, AnswersFile, CollectInput};
use crate::config::{self, CellConfig};
use crate::gitx::{self, Source};
use crate::render::{self, RenderedFile};
use crate::report::{GapNotice, Report};
use crate::{exit, WResult, Werr};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub struct CommonOpts {
    pub data: Vec<(String, String)>,
    pub data_files: Vec<PathBuf>,
    pub defaults: bool,
    pub interactive: bool,
    pub no_tasks: bool,
    pub json: bool,
}

impl CommonOpts {
    fn collect_input(&self, previous: Option<render::Answers>) -> WResult<CollectInput> {
        let mut files = Vec::new();
        for f in &self.data_files {
            files.push(answers::load_answers_map(f)?);
        }
        Ok(CollectInput {
            previous,
            files,
            data: self.data.clone(),
            interactive: self.interactive,
            use_defaults_silently: self.defaults,
        })
    }
}

/// Resolve the cell directory inside a source checkout.
fn resolve_cell(source: &Source) -> WResult<(PathBuf, CellConfig)> {
    let root = &source.checkout;
    if let Some(sub) = &source.subdir {
        let cell = root.join(sub);
        let cfg = config::load_config(&cell).map_err(|e| {
            Werr::invalid(format!(
                "no wannier.yml in subdir `{sub}` of the template source: {}",
                e.message
            ))
        })?;
        return Ok((cell, cfg));
    }
    if root.join(config::CONFIG_NAME).exists() {
        let cfg = config::load_config(root)?;
        if let Some(sub) = &cfg.subdirectory {
            let cell = root.join(sub);
            let cfg2 = config::load_config(&cell)?;
            return Ok((cell, cfg2));
        }
        return Ok((root.clone(), cfg));
    }
    Err(Werr::invalid(
        "template source has no wannier.yml at its root and no subdirectory was given",
    ))
}

fn cell_rel(source: &Source, cell: &Path) -> Option<String> {
    if let Some(sub) = &source.subdir {
        return Some(sub.clone());
    }
    cell.strip_prefix(&source.checkout)
        .ok()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .filter(|s| !s.is_empty())
}

fn matches_any(patterns: &[String], path: &str) -> bool {
    patterns.iter().any(|p| {
        glob::Pattern::new(p)
            .map(|g| g.matches(path))
            .unwrap_or(false)
    })
}

fn set_perms(path: &Path, exec: bool) -> WResult<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(
            path,
            std::fs::Permissions::from_mode(if exec { 0o755 } else { 0o644 }),
        )?;
    }
    #[cfg(not(unix))]
    let _ = (path, exec);
    Ok(())
}

fn write_file(dst: &Path, f: &RenderedFile) -> WResult<()> {
    let target = dst.join(&f.path);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&target, &f.bytes)?;
    set_perms(&target, f.exec)?;
    Ok(())
}

fn read_project_file(dst: &Path, rel: &str) -> Option<Vec<u8>> {
    std::fs::read(dst.join(rel)).ok()
}

/// Run template tasks under the E-1.4 fence. Returns the commands run.
/// Non-interactive (agent) runs default to tasks OFF unless the cell
/// marks its tasks agent-safe; `--no-tasks` always wins.
fn run_tasks(
    cfg: &CellConfig,
    dst: &Path,
    opts: &CommonOpts,
    deterministic_only: bool,
) -> WResult<Vec<String>> {
    if opts.no_tasks {
        return Ok(Vec::new());
    }
    if !opts.interactive && !cfg.tasks_agent_safe {
        return Ok(Vec::new());
    }
    let mut ran = Vec::new();
    for t in &cfg.tasks {
        if deterministic_only && !t.deterministic {
            continue;
        }
        let status = std::process::Command::new("sh")
            .arg("-c")
            .arg(&t.command)
            .current_dir(dst)
            .status()
            .map_err(|e| Werr::failure(format!("task `{}`: cannot run: {e}", t.command)))?;
        if !status.success() {
            return Err(Werr::failure(format!(
                "task `{}` failed with {status}",
                t.command
            )));
        }
        ran.push(t.command.clone());
    }
    Ok(ran)
}

fn publish_cues(cfg: &CellConfig, report: &mut Report) {
    if let Some(p) = &cfg.publish {
        report.publish_cues = p.cues.clone();
    }
}

fn gap_notice(cfg: &CellConfig, report: &mut Report) {
    if let Some(g) = &cfg.gap {
        report.gap = Some(GapNotice {
            register: g.clone(),
            entry: g.clone(),
        });
    }
}

// ---------------------------------------------------------------- copy

pub fn op_copy(
    src_arg: &str,
    dst: &Path,
    ref_: Option<&str>,
    force: bool,
    opts: &CommonOpts,
) -> WResult<(Report, u8)> {
    let mut report = Report::new("copy");
    let dst_existed = dst.exists();
    if dst_existed && !force {
        let mut rd = std::fs::read_dir(dst)?;
        if rd.next().is_some() {
            return Err(Werr::failure(format!(
                "destination {} exists and is not empty (use --force to scaffold into it)",
                dst.display()
            )));
        }
    }
    let result = copy_inner(src_arg, dst, ref_, opts, &mut report);
    if result.is_err() && !dst_existed {
        // cleanup_on_error (B-16): a destination we created is removed.
        let _ = std::fs::remove_dir_all(dst);
    }
    result.map(|()| (report, exit::OK))
}

fn copy_inner(
    src_arg: &str,
    dst: &Path,
    ref_: Option<&str>,
    opts: &CommonOpts,
    report: &mut Report,
) -> WResult<()> {
    let source = gitx::resolve(src_arg, ref_)?;
    let (cell, cfg) = resolve_cell(&source)?;
    config::check_min_version(&cfg)?;
    report.source = Some(source.given.clone());
    report.commit = Some(gitx::commit_label(&source.tag, &source.sha));
    report.cell = cell_rel(&source, &cell);
    gap_notice(&cfg, report);

    let collected = answers::collect(&cfg, &opts.collect_input(None)?)?;
    let files = render::render_cell(&cell, &cfg, &collected.answers)?;

    std::fs::create_dir_all(dst)?;
    for f in &files {
        if matches_any(&cfg.skip_if_exists, &f.path) && read_project_file(dst, &f.path).is_some() {
            report
                .notes
                .push(format!("skip_if_exists: kept {}", f.path));
            continue;
        }
        write_file(dst, f)?;
        report.files_written.push(f.path.clone());
    }
    let ran = run_tasks(&cfg, dst, opts, false)?;
    report.tasks_run = ran.clone();

    let mut oplog = vec![format!(
        "copy src={} commit={}",
        source.given,
        gitx::commit_label(&source.tag, &source.sha)
    )];
    for t in &ran {
        oplog.push(format!("task: {t}"));
    }
    let af = AnswersFile {
        src_path: source.given.clone(),
        commit: gitx::commit_label(&source.tag, &source.sha),
        cell: cell_rel(&source, &cell),
        spine: cfg.spine.as_ref().map(|s| s.version.clone()),
        gap: cfg.gap.clone(),
        answers: collected.recordable,
        oplog,
    };
    answers::write_answers_file(&dst.join(&cfg.answers_file), &af)?;
    publish_cues(&cfg, report);
    Ok(())
}

// -------------------------------------------------------------- update

pub fn op_update(dst: &Path, ref_: Option<&str>, opts: &CommonOpts) -> WResult<(Report, u8)> {
    let mut report = Report::new("update");
    // Precondition (B-17): a git-backed project must be git-clean.
    if dst.join(".git").exists() {
        let dirty = gitx::git(&["status", "--porcelain"], Some(dst))?;
        if !dirty.trim().is_empty() {
            return Err(Werr::failure(
                "update requires a git-clean project tree; commit or stash local changes first",
            ));
        }
    }
    let af = answers::read_answers_file(&dst.join(config::DEFAULT_ANSWERS_FILE))
        .or_else(|_| find_answers(dst))?;
    let old_sha = gitx::commit_sha(&af.commit)
        .ok_or_else(|| Werr::broken("answers file `_commit` carries no usable SHA"))?;

    // Base: re-render the OLD template version with recorded answers.
    let old_source = gitx::resolve(&af.src_path, Some(&old_sha))?;
    let (old_cell, old_cfg) = resolve_cell(&old_source)?;
    let base = render::render_cell(&old_cell, &old_cfg, &af.answers)?;
    let base_map: BTreeMap<String, RenderedFile> =
        base.into_iter().map(|f| (f.path.clone(), f)).collect();

    // New render with re-collected answers (B-9, recorded as defaults).
    let new_source = gitx::resolve(&af.src_path, ref_)?;
    let (new_cell, new_cfg) = resolve_cell(&new_source)?;
    config::check_min_version(&new_cfg)?;
    report.source = Some(new_source.given.clone());
    report.commit = Some(gitx::commit_label(&new_source.tag, &new_source.sha));
    report.cell = cell_rel(&new_source, &new_cell);
    gap_notice(&new_cfg, &mut report);
    let collected = answers::collect(&new_cfg, &opts.collect_input(Some(af.answers.clone()))?)?;
    let new_files = render::render_cell(&new_cell, &new_cfg, &collected.answers)?;
    let new_map: BTreeMap<String, RenderedFile> =
        new_files.into_iter().map(|f| (f.path.clone(), f)).collect();

    let mut paths: Vec<String> = base_map.keys().chain(new_map.keys()).cloned().collect();
    paths.sort();
    paths.dedup();

    for path in &paths {
        let b = base_map.get(path);
        let n = new_map.get(path);
        let proj = read_project_file(dst, path);
        if matches_any(&new_cfg.skip_if_exists, path) {
            // Always ensured, never overwritten (B-5).
            if proj.is_none() {
                if let Some(nf) = n {
                    write_file(dst, nf)?;
                    report.files_written.push(path.clone());
                }
            }
            continue;
        }
        match (b, n, proj) {
            (Some(bf), Some(nf), Some(p)) => {
                if p == bf.bytes {
                    if nf.bytes != bf.bytes {
                        write_file(dst, nf)?;
                        report.files_changed.push(path.clone());
                    }
                } else if p == nf.bytes {
                    // Already at the new render (or coincidentally equal).
                } else if nf.bytes == bf.bytes {
                    // Template unchanged; the project's edit stands.
                } else {
                    // Conflict (SD-6, rej mode): file left at the new
                    // render; the project's hunks land in `<path>.rej`.
                    write_file(dst, nf)?;
                    let rej = unified_diff(&bf.bytes, &p, path);
                    std::fs::write(dst.join(format!("{path}.rej")), rej)?;
                    report.conflicts.push(path.clone());
                }
            }
            (Some(_), Some(_), None) => {
                // Project deleted a template-owned path: respected (B-19).
                report.notes.push(format!("deleted path respected: {path}"));
            }
            (Some(bf), None, Some(p)) => {
                if p == bf.bytes {
                    std::fs::remove_file(dst.join(path))?;
                    report.files_deleted.push(path.clone());
                } else {
                    report.notes.push(format!(
                        "kept locally modified file removed from template: {path}"
                    ));
                }
            }
            (Some(_), None, None) => {}
            (None, Some(nf), Some(p)) => {
                if p != nf.bytes {
                    // Template added a path the project already owns:
                    // the project's file stands; the new render is
                    // surfaced as a .rej patch for a human to apply.
                    let rej = unified_diff(&p, &nf.bytes, path);
                    std::fs::write(dst.join(format!("{path}.rej")), rej)?;
                    report.conflicts.push(path.clone());
                }
            }
            (None, Some(nf), None) => {
                write_file(dst, nf)?;
                report.files_written.push(path.clone());
            }
            (None, None, _) => unreachable!(),
        }
    }

    let ran = run_tasks(&new_cfg, dst, opts, false)?;
    report.tasks_run = ran.clone();
    let mut oplog = af.oplog.clone();
    oplog.push(format!(
        "update commit={}",
        gitx::commit_label(&new_source.tag, &new_source.sha)
    ));
    for t in &ran {
        oplog.push(format!("task: {t}"));
    }
    let new_af = AnswersFile {
        src_path: af.src_path.clone(),
        commit: gitx::commit_label(&new_source.tag, &new_source.sha),
        cell: cell_rel(&new_source, &new_cell).or(af.cell.clone()),
        spine: new_cfg.spine.as_ref().map(|s| s.version.clone()),
        gap: new_cfg.gap.clone(),
        answers: collected.recordable,
        oplog,
    };
    answers::write_answers_file(&dst.join(&new_cfg.answers_file), &new_af)?;
    publish_cues(&new_cfg, &mut report);
    let code = if report.conflicts.is_empty() {
        exit::OK
    } else {
        exit::CONFLICTS
    };
    Ok((report, code))
}

fn find_answers(dst: &Path) -> WResult<AnswersFile> {
    // The answers file name is fixed in v1 (SD-5); this fallback only
    // produces the proper broken-error when it is absent.
    answers::read_answers_file(&dst.join(config::DEFAULT_ANSWERS_FILE))
}

// -------------------------------------------------------------- recopy

pub fn op_recopy(dst: &Path, ref_: Option<&str>, opts: &CommonOpts) -> WResult<(Report, u8)> {
    let mut report = Report::new("recopy");
    let af = answers::read_answers_file(&dst.join(config::DEFAULT_ANSWERS_FILE))?;
    let old_sha = gitx::commit_sha(&af.commit)
        .ok_or_else(|| Werr::broken("answers file `_commit` carries no usable SHA"))?;
    let old_source = gitx::resolve(&af.src_path, Some(&old_sha))?;
    let (old_cell, old_cfg) = resolve_cell(&old_source)?;
    let base = render::render_cell(&old_cell, &old_cfg, &af.answers)?;

    let source = gitx::resolve(&af.src_path, ref_)?;
    let (cell, cfg) = resolve_cell(&source)?;
    config::check_min_version(&cfg)?;
    report.source = Some(source.given.clone());
    report.commit = Some(gitx::commit_label(&source.tag, &source.sha));
    let files = render::render_cell(&cell, &cfg, &af.answers)?;
    let new_paths: std::collections::BTreeSet<String> =
        files.iter().map(|f| f.path.clone()).collect();
    // B-21: overwrite templated paths, drop owned paths the new
    // render no longer produces; project-owned files are untouched.
    for f in &base {
        if !new_paths.contains(&f.path) && read_project_file(dst, &f.path).is_some() {
            std::fs::remove_file(dst.join(&f.path))?;
            report.files_deleted.push(f.path.clone());
        }
    }
    for f in &files {
        write_file(dst, f)?;
        report.files_written.push(f.path.clone());
    }
    let ran = run_tasks(&cfg, dst, opts, false)?;
    report.tasks_run = ran.clone();
    let mut oplog = af.oplog.clone();
    oplog.push(format!(
        "recopy commit={}",
        gitx::commit_label(&source.tag, &source.sha)
    ));
    for t in &ran {
        oplog.push(format!("task: {t}"));
    }
    let new_af = AnswersFile {
        commit: gitx::commit_label(&source.tag, &source.sha),
        cell: cell_rel(&source, &cell).or(af.cell.clone()),
        spine: cfg.spine.as_ref().map(|s| s.version.clone()),
        gap: cfg.gap.clone(),
        answers: af.answers.clone(),
        oplog,
        ..af
    };
    answers::write_answers_file(&dst.join(&cfg.answers_file), &new_af)?;
    publish_cues(&cfg, &mut report);
    Ok((report, exit::OK))
}

// -------------------------------------------------------- check-update

pub fn op_check_update(dst: &Path) -> WResult<(Report, u8)> {
    let mut report = Report::new("check-update");
    let af = answers::read_answers_file(&dst.join(config::DEFAULT_ANSWERS_FILE))?;
    let source = gitx::resolve(&af.src_path, None)?;
    report.source = Some(af.src_path.clone());
    report.commit = Some(af.commit.clone());
    report.latest_commit = Some(gitx::commit_label(&source.tag, &source.sha));
    let recorded_sha = gitx::commit_sha(&af.commit);
    let available = match (&source.tag, recorded_sha.as_deref()) {
        _ if recorded_sha.as_deref() == Some(source.sha.as_str()) => false,
        (Some(latest), _) => gitx::commit_tag(&af.commit).as_deref() != Some(latest.as_str()),
        (None, _) => true,
    };
    report.update_available = Some(available);
    Ok((
        report,
        if available {
            exit::DRIFT_OR_UPDATE
        } else {
            exit::OK
        },
    ))
}

// -------------------------------------------------------------- verify

pub fn op_verify(dst: &Path, opts: &CommonOpts) -> WResult<(Report, u8)> {
    let mut report = Report::new("verify");
    let af = answers::read_answers_file(&dst.join(config::DEFAULT_ANSWERS_FILE))?;
    let sha = gitx::commit_sha(&af.commit)
        .ok_or_else(|| Werr::broken("answers file `_commit` carries no usable SHA"))?;
    let source = gitx::resolve(&af.src_path, Some(&sha))?;
    let (cell, cfg) = resolve_cell(&source)?;
    report.source = Some(af.src_path.clone());
    report.commit = Some(af.commit.clone());
    report.cell = cell_rel(&source, &cell);
    gap_notice(&cfg, &mut report);

    let mut broken: Vec<String> = Vec::new();

    // Conflict artifacts present = broken (E-7.2).
    let mut rej_found = Vec::new();
    collect_rej(dst, dst, &mut rej_found);
    if !rej_found.is_empty() {
        broken.push(format!(
            "conflict artifacts present: {}",
            rej_found.join(", ")
        ));
    }

    // Catalogue resolution (SPEC §5.1): every catalogue.yml entry in
    // the source repo must resolve to a real cell at its pinned ref.
    let catalogue = source.checkout.join("catalogue.yml");
    if catalogue.exists() {
        if let Err(e) = check_catalogue(&source.checkout, &catalogue) {
            broken.push(format!("catalogue: {}", e.message));
        }
    }

    // Render into scratch; declared-deterministic tasks run there so
    // their outputs are in verify's scope (E-1.4b).
    let rendered = render::render_cell(&cell, &cfg, &af.answers)?;
    let render_map: BTreeMap<String, RenderedFile> = if cfg.tasks.iter().any(|t| t.deterministic) {
        let scratch = tempfile::tempdir()?;
        for f in &rendered {
            write_file(scratch.path(), f)?;
        }
        let task_opts = CommonOpts {
            data: Vec::new(),
            data_files: Vec::new(),
            defaults: true,
            interactive: true, // scratch render: tasks allowed here
            no_tasks: false,
            json: opts.json,
        };
        run_tasks(&cfg, scratch.path(), &task_opts, true)?;
        read_tree(scratch.path())?
    } else {
        rendered.into_iter().map(|f| (f.path.clone(), f)).collect()
    };

    // GAP cells: the project must contain exactly the stub (E-5.2).
    if af.gap.is_some() || cfg.gap.is_some() {
        let mut owned: Vec<String> = Vec::new();
        collect_files(dst, dst, &cfg.answers_file, &mut owned);
        owned.sort();
        if owned != vec!["GAP.md".to_string()] {
            broken.push(format!(
                "gap cell must render exactly GAP.md; project carries: {}",
                owned.join(", ")
            ));
        }
    }

    // Spine presence (E-4.3).
    if let Some(spine) = &cfg.spine {
        for req in &spine.required {
            if read_project_file(dst, req).is_none() {
                broken.push(format!("spine file missing: {req}"));
            }
        }
    }

    let mut drift_count = 0usize;
    for (path, f) in &render_map {
        match read_project_file(dst, path) {
            None => {
                // Project-deleted template paths are respected (E-7.3).
                report.drift.push(format!("{path}: missing — respected"));
                drift_count += 1;
            }
            Some(bytes) if bytes == f.bytes => {
                report.drift.push(format!("{path}: identical"));
            }
            Some(_) => {
                report.drift.push(format!("{path}: modified"));
                drift_count += 1;
            }
        }
    }

    for b in &broken {
        report.notes.push(format!("broken: {b}"));
    }
    let code = if !broken.is_empty() {
        exit::BROKEN
    } else if drift_count > 0 {
        exit::DRIFT_OR_UPDATE
    } else {
        exit::OK
    };
    Ok((report, code))
}

fn collect_rej(dir: &Path, base: &Path, out: &mut Vec<String>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                if e.file_name() != ".git" {
                    collect_rej(&p, base, out);
                }
            } else if p.extension().map(|x| x == "rej").unwrap_or(false) {
                out.push(
                    p.strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
}

fn collect_files(dir: &Path, base: &Path, skip_name: &str, out: &mut Vec<String>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                if e.file_name() != ".git" {
                    collect_files(&p, base, skip_name, out);
                }
            } else {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                if rel != skip_name {
                    out.push(rel);
                }
            }
        }
    }
}

fn read_tree(dir: &Path) -> WResult<BTreeMap<String, RenderedFile>> {
    let mut out = BTreeMap::new();
    let mut files = Vec::new();
    collect_files(dir, dir, "\u{0}never", &mut files);
    for rel in files {
        let abs = dir.join(&rel);
        let bytes = std::fs::read(&abs)?;
        #[cfg(unix)]
        let exec = {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(&abs)?.permissions().mode() & 0o111 != 0
        };
        #[cfg(not(unix))]
        let exec = false;
        out.insert(
            rel.clone(),
            RenderedFile {
                path: rel,
                bytes,
                exec,
            },
        );
    }
    Ok(out)
}

fn check_catalogue(repo: &Path, catalogue_path: &Path) -> WResult<()> {
    let text = std::fs::read_to_string(catalogue_path)?;
    let doc: serde_yaml::Value = serde_yaml::from_str(&text)?;
    let cells = doc
        .get("cells")
        .and_then(|c| c.as_sequence())
        .ok_or_else(|| Werr::invalid("catalogue.yml: missing `cells` list"))?;
    for entry in cells {
        let path = entry
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| Werr::invalid("catalogue entry missing `path`"))?;
        let ref_ = entry
            .get("ref")
            .and_then(|v| v.as_str())
            .ok_or_else(|| Werr::invalid("catalogue entry missing `ref`"))?;
        let marker = format!("{path}/{}", config::CONFIG_NAME);
        if !gitx::cat_file_exists(repo, ref_, &marker) {
            return Err(Werr::invalid(format!(
                "catalogue entry {path}@{ref_} does not resolve to a cell"
            )));
        }
    }
    Ok(())
}

// ------------------------------------------------------------ scaffold

/// E-2.1 addressing sugar: `scaffold <lang>[/<framework>/<use-case>]`
/// resolves against the configured language-repo roots.
pub fn op_scaffold(
    address: &str,
    dst: &Path,
    roots: &[PathBuf],
    force: bool,
    opts: &CommonOpts,
) -> WResult<(Report, u8)> {
    let parts: Vec<&str> = address.split('/').collect();
    let (lang, cell_rel) = match parts.as_slice() {
        [lang] => (*lang, "template".to_string()),
        [lang, fw, uc] => (*lang, format!("templates/{fw}/{uc}")),
        _ => {
            return Err(Werr::invalid(
                "scaffold address must be <lang> or <lang>/<framework>/<use-case>",
            ))
        }
    };
    // Roots are wannier-tree roots: a root holds one directory per
    // language (PLAN D2 layout), and the language dir is a subdir of
    // the root's git repo.
    for root in roots {
        if root.join(lang).is_dir() {
            let src_arg = format!("{}//{lang}/{cell_rel}", root.display());
            return op_copy(&src_arg, dst, None, force, opts);
        }
    }
    Err(Werr::invalid(format!(
        "no language repo for `{lang}` under the configured roots"
    )))
}

// --------------------------------------------------------- diff (.rej)

/// A minimal unified diff (base -> other) with 3 lines of context,
/// used for `.rej` conflict files (SD-6).
pub fn unified_diff(base: &[u8], other: &[u8], path: &str) -> String {
    let a: Vec<String> = String::from_utf8_lossy(base)
        .lines()
        .map(|s| s.to_string())
        .collect();
    let b: Vec<String> = String::from_utf8_lossy(other)
        .lines()
        .map(|s| s.to_string())
        .collect();
    // LCS table (files on this path are human-scale; cap for safety).
    if a.len() > 4000 || b.len() > 4000 {
        return format!(
            "--- a/{path}\n+++ b/{path}\n@@ -1,{} +1,{} @@\n{}\n",
            a.len(),
            b.len(),
            b.join("\n")
        );
    }
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    // Edit script: (kind, line) kind in {' ', '-', '+'}
    let mut script: Vec<(char, String)> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if a[i] == b[j] {
            script.push((' ', a[i].clone()));
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            script.push(('-', a[i].clone()));
            i += 1;
        } else {
            script.push(('+', b[j].clone()));
            j += 1;
        }
    }
    while i < n {
        script.push(('-', a[i].clone()));
        i += 1;
    }
    while j < m {
        script.push(('+', b[j].clone()));
        j += 1;
    }
    // Group into hunks with 3 context lines.
    let ctx = 3;
    let mut out = format!("--- a/{path}\n+++ b/{path}\n");
    let change_idx: Vec<usize> = script
        .iter()
        .enumerate()
        .filter(|(_, (k, _))| *k != ' ')
        .map(|(idx, _)| idx)
        .collect();
    if change_idx.is_empty() {
        return out;
    }
    let mut groups: Vec<(usize, usize)> = Vec::new();
    let (mut gs, mut ge) = (change_idx[0], change_idx[0]);
    for &idx in &change_idx[1..] {
        if idx - ge <= 2 * ctx + 1 {
            ge = idx;
        } else {
            groups.push((gs, ge));
            gs = idx;
            ge = idx;
        }
    }
    groups.push((gs, ge));
    // Prefix counts for hunk headers.
    let mut a_pos = vec![0usize; script.len() + 1];
    let mut b_pos = vec![0usize; script.len() + 1];
    for (idx, (k, _)) in script.iter().enumerate() {
        a_pos[idx + 1] = a_pos[idx] + usize::from(*k != '+');
        b_pos[idx + 1] = b_pos[idx] + usize::from(*k != '-');
    }
    for (gs, ge) in groups {
        let start = gs.saturating_sub(ctx);
        let end = (ge + ctx + 1).min(script.len());
        out.push_str(&format!(
            "@@ -{},{} +{},{} @@\n",
            a_pos[start] + 1,
            a_pos[end] - a_pos[start],
            b_pos[start] + 1,
            b_pos[end] - b_pos[start]
        ));
        for (k, line) in &script[start..end] {
            out.push_str(&format!("{k}{line}\n"));
        }
    }
    out
}
