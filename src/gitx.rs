//! Git interaction via the system git binary (SPEC §3: shell out,
//! never bind a git library).

use crate::{WResult, Werr};
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn git(args: &[&str], cwd: Option<&Path>) -> WResult<String> {
    let mut cmd = Command::new("git");
    cmd.args(args);
    if let Some(d) = cwd {
        cmd.current_dir(d);
    }
    let out = cmd
        .output()
        .map_err(|e| Werr::failure(format!("cannot run git: {e}")))?;
    if !out.status.success() {
        return Err(Werr::failure(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
}

pub fn git_ok(args: &[&str], cwd: Option<&Path>) -> bool {
    let mut cmd = Command::new("git");
    cmd.args(args);
    if let Some(d) = cwd {
        cmd.current_dir(d);
    }
    matches!(cmd.output(), Ok(o) if o.status.success())
}

/// A resolved template source: a scratch checkout at a pinned ref.
pub struct Source {
    /// Scratch checkout directory (kept alive by the TempDir handle).
    pub _scratch: tempfile::TempDir,
    pub checkout: PathBuf,
    /// The source as the user gave it (recorded in the answers file).
    pub given: String,
    /// Subdirectory inside the repo addressing the cell, if any.
    pub subdir: Option<String>,
    /// Resolved tag name, when the ref is (or exactly matches) a tag.
    pub tag: Option<String>,
    /// Resolved commit SHA (full).
    pub sha: String,
}

/// Split `<base>//<subdir>`; the `//` is searched after any `://`.
pub fn split_subdir(src: &str) -> (String, Option<String>) {
    let start = match src.find("://") {
        Some(i) => i + 3,
        None => 0,
    };
    if let Some(rel) = src[start..].find("//") {
        let cut = start + rel;
        let sub = src[cut + 2..].trim_matches('/');
        (
            src[..cut].to_string(),
            if sub.is_empty() {
                None
            } else {
                Some(sub.to_string())
            },
        )
    } else {
        (src.to_string(), None)
    }
}

fn is_url(s: &str) -> bool {
    s.contains("://") || s.ends_with(".git") || s.starts_with("git@")
}

/// Parse a tag name into (prefix, semver): `v1.2.3` -> ("", 1.2.3),
/// `rust/v1.3.0` -> ("rust", 1.3.0). None when not semver-shaped.
fn parse_tag(tag: &str) -> Option<(String, semver::Version)> {
    let (prefix, ver) = match tag.rfind('/') {
        Some(i) => (tag[..i].to_string(), &tag[i + 1..]),
        None => (String::new(), tag),
    };
    let ver = ver.strip_prefix('v')?;
    semver::Version::parse(ver).ok().map(|v| (prefix, v))
}

/// The latest stable semver tag in the repo, optionally restricted to
/// one path prefix (E-2.2 path-prefixed tags). Falls back to a
/// prerelease only when no stable tag exists.
pub fn latest_tag(repo: &Path, prefix: Option<&str>) -> WResult<Option<String>> {
    let out = git(&["tag", "--list"], Some(repo))?;
    let mut best_stable: Option<(semver::Version, String)> = None;
    let mut best_any: Option<(semver::Version, String)> = None;
    for line in out.lines() {
        let tag = line.trim();
        if let Some((pfx, ver)) = parse_tag(tag) {
            if let Some(want) = prefix {
                if pfx != want {
                    continue;
                }
            }
            if ver.pre.is_empty() && best_stable.as_ref().is_none_or(|(b, _)| ver > *b) {
                best_stable = Some((ver.clone(), tag.to_string()));
            }
            if best_any.as_ref().is_none_or(|(b, _)| ver > *b) {
                best_any = Some((ver, tag.to_string()));
            }
        }
    }
    Ok(best_stable.or(best_any).map(|(_, t)| t))
}

/// Clone `src` into a scratch dir and check out `ref` (or the latest
/// semver tag, or HEAD when the repo has no tags).
pub fn resolve(src: &str, ref_: Option<&str>) -> WResult<Source> {
    let (base, subdir) = split_subdir(src);
    let scratch = tempfile::tempdir().map_err(|e| Werr::failure(format!("tempdir: {e}")))?;
    let checkout = scratch.path().join("repo");
    if is_url(&base) {
        git(&["clone", "-q", &base, checkout.to_str().unwrap()], None)?;
    } else {
        let p = Path::new(&base);
        if !p.is_dir() {
            return Err(Werr::invalid(format!("template source not found: {base}")));
        }
        // Clone (never mutate the operator's own repo).
        git(&["clone", "-q", &base, checkout.to_str().unwrap()], None)?;
    }
    // Tag prefix for the default ref: the first component of the
    // subdir path (language dir), when a subdir was given.
    let prefix = subdir
        .as_ref()
        .and_then(|s| s.split('/').next().map(|x| x.to_string()));
    let chosen_ref: Option<String> = match ref_ {
        Some(r) => Some(r.to_string()),
        None => latest_tag(&checkout, prefix.as_deref())?,
    };
    if let Some(r) = &chosen_ref {
        git(&["checkout", "-q", r], Some(&checkout))?;
    }
    let sha = git(&["rev-parse", "HEAD"], Some(&checkout))?;
    // Tag: the requested ref when it is a tag, else an exact-match tag.
    let tag = match &chosen_ref {
        Some(r)
            if git_ok(
                &["rev-parse", "-q", "--verify", &format!("refs/tags/{r}")],
                Some(&checkout),
            ) =>
        {
            Some(r.clone())
        }
        _ => git(&["describe", "--tags", "--exact-match"], Some(&checkout)).ok(),
    };
    Ok(Source {
        _scratch: scratch,
        checkout,
        given: src.to_string(),
        subdir,
        tag,
        sha,
    })
}

/// `_commit` recorded value: `tag (sha)` when tagged, else the SHA
/// (E-1.5: tag + SHA, so a moved tag cannot change the meaning).
pub fn commit_label(tag: &Option<String>, sha: &str) -> String {
    match tag {
        Some(t) => format!("{t} ({sha})"),
        None => sha.to_string(),
    }
}

/// Extract the SHA from a recorded `_commit` value.
pub fn commit_sha(label: &str) -> Option<String> {
    if let Some(open) = label.rfind('(') {
        let inner = label[open + 1..].trim_end_matches(')');
        if inner.len() >= 7 && inner.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(inner.to_string());
        }
    }
    let bare = label.trim();
    if bare.len() >= 7 && bare.chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(bare.to_string());
    }
    None
}

/// Extract the tag from a recorded `_commit` value, if any.
pub fn commit_tag(label: &str) -> Option<String> {
    if let Some(open) = label.rfind(" (") {
        return Some(label[..open].to_string());
    }
    None
}

/// Does `path` exist as a file in the repo at `ref`? (Catalogue check.)
pub fn cat_file_exists(repo: &Path, ref_: &str, path: &str) -> bool {
    git_ok(&["cat-file", "-e", &format!("{ref_}:{path}")], Some(repo))
}
