//! Rendering — the closed, deterministic core (SPEC E-1).
//!
//! The MiniJinja environment is frozen: strict undefined behaviour,
//! no autoescape, and MiniJinja's built-in surface only — which
//! contains no clock, hostname, environment, randomness, or
//! filesystem access. A template calling a helper outside that
//! surface fails the render loudly (undefined-call error).

use crate::config::{CellConfig, GapDetail};
use crate::{exit, WResult, Werr};
use minijinja::{Environment, UndefinedBehavior};
use serde_yaml::Value as YValue;
use std::collections::BTreeMap;
use std::path::Path;

pub type Answers = BTreeMap<String, YValue>;

pub fn make_env() -> Environment<'static> {
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);
    env.set_auto_escape_callback(|_| minijinja::AutoEscape::None);
    // A template file's final newline is content, not markup.
    env.set_keep_trailing_newline(true);
    env
}

/// Convert answers to a MiniJinja context value.
pub fn context(answers: &Answers) -> minijinja::Value {
    let mut map = serde_json::Map::new();
    for (k, v) in answers {
        if let Ok(jv) = serde_json::to_value(v) {
            map.insert(k.clone(), jv);
        }
    }
    minijinja::Value::from_serialize(serde_json::Value::Object(map))
}

/// Render one template string against the answers.
pub fn render_str(env: &Environment, src: &str, answers: &Answers, what: &str) -> WResult<String> {
    let tmpl = env.template_from_str(src).map_err(|e| {
        Werr::new(
            exit::INVALID_TEMPLATE,
            format!("{what}: template parse: {e}"),
        )
    })?;
    let out = tmpl
        .render(context(answers))
        .map_err(|e| Werr::new(exit::INVALID_TEMPLATE, format!("{what}: render: {e}")))?;
    // E-1.1: LF line endings in rendered text regardless of host.
    Ok(out.replace("\r\n", "\n"))
}

#[derive(Debug, Clone)]
pub struct RenderedFile {
    /// POSIX-style relative path in the output tree.
    pub path: String,
    pub bytes: Vec<u8>,
    pub exec: bool,
}

/// Exclusion matching (B-4): glob patterns with `!` negation; the
/// last matching pattern decides.
fn excluded(patterns: &[String], rel: &str) -> bool {
    let mut state = false;
    for p in patterns {
        let (neg, pat) = match p.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, p.as_str()),
        };
        if let Ok(g) = glob::Pattern::new(pat) {
            if g.matches(rel) {
                state = !neg;
            }
        }
    }
    state
}

/// Validate a rendered output path (adversarial surface, SPEC §8):
/// relative, no `..`, no empty/dot components, no backslashes.
fn validate_rel_path(p: &str) -> WResult<()> {
    if p.is_empty() || p.starts_with('/') || p.contains('\\') {
        return Err(Werr::invalid(format!("unsafe rendered path: `{p}`")));
    }
    for part in p.split('/') {
        if part == ".." || part == "." || part.is_empty() {
            return Err(Werr::invalid(format!("unsafe rendered path: `{p}`")));
        }
    }
    Ok(())
}

fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, std::path::PathBuf)>) -> WResult<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let path = e.path();
        let rel = path
            .strip_prefix(base)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if e.file_type()?.is_dir() {
            if e.file_name() == ".git" {
                continue;
            }
            walk(&path, base, out)?;
        } else if e.file_type()?.is_file() {
            out.push((rel, path));
        } else {
            // Symlinks and other special files are refused: a template
            // must not smuggle a link out of the destination tree.
            return Err(Werr::invalid(format!(
                "template contains a non-regular file: {rel}"
            )));
        }
    }
    Ok(())
}

/// Render a whole cell into memory. Deterministic order (sorted walk).
pub fn render_cell(
    cell_dir: &Path,
    cfg: &CellConfig,
    answers: &Answers,
) -> WResult<Vec<RenderedFile>> {
    // GAP-DOCUMENTED cells render exactly one artefact (E-5).
    if let Some(gap) = &cfg.gap {
        let detail = cfg.gap_detail.clone().unwrap_or(GapDetail {
            unblocks: String::new(),
            obtaining: String::new(),
            todo: String::new(),
            chain: Vec::new(),
        });
        return Ok(vec![RenderedFile {
            path: "GAP.md".to_string(),
            bytes: gap_stub(gap, &detail).into_bytes(),
            exec: false,
        }]);
    }

    // File root: `<cell>/template/` when present (PLAN §1.2 layout),
    // else the cell dir itself (SPEC B-3 shape).
    let tmpl_sub = cell_dir.join("template");
    let root: &Path = if tmpl_sub.is_dir() {
        &tmpl_sub
    } else {
        cell_dir
    };

    let env = make_env();
    let mut files = Vec::new();
    walk(root, root, &mut files)?;
    let mut out: Vec<RenderedFile> = Vec::new();
    for (rel, abs) in files {
        if root == cell_dir && rel == crate::config::CONFIG_NAME {
            continue; // the config file is always excluded (B-4)
        }
        if excluded(&cfg.exclude, &rel) {
            continue;
        }
        let is_tmpl = rel.ends_with(&cfg.templates_suffix);
        let out_rel_raw = if is_tmpl {
            rel[..rel.len() - cfg.templates_suffix.len()].to_string()
        } else {
            rel.clone()
        };
        // Paths render too (B-11); an empty render omits the file.
        let out_rel = render_str(&env, &out_rel_raw, answers, &format!("path {rel}"))?;
        let out_rel = out_rel.trim().to_string();
        if out_rel.is_empty() {
            continue;
        }
        validate_rel_path(&out_rel)?;
        if out_rel == cfg.answers_file {
            return Err(Werr::invalid(format!(
                "template renders over the answers file: {out_rel}"
            )));
        }
        let raw = std::fs::read(&abs)?;
        let bytes = if is_tmpl {
            let text = String::from_utf8(raw)
                .map_err(|_| Werr::invalid(format!("template file {rel} is not valid UTF-8")))?;
            render_str(&env, &text, answers, &format!("file {rel}"))?.into_bytes()
        } else {
            raw
        };
        #[cfg(unix)]
        let exec = {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(&abs)?.permissions().mode() & 0o111 != 0
        };
        #[cfg(not(unix))]
        let exec = false;
        out.push(RenderedFile {
            path: out_rel,
            bytes,
            exec,
        });
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    // Duplicate output paths are a template error, never a coin flip.
    for w in out.windows(2) {
        if w[0].path == w[1].path {
            return Err(Werr::invalid(format!(
                "two template files render to the same path: {}",
                w[0].path
            )));
        }
    }
    Ok(out)
}

/// The GAP.md stub (E-5.1): register entry, what it unblocks, what
/// obtaining it takes, the deferred TO-DO, the prerequisite chain.
pub fn gap_stub(register_ref: &str, d: &GapDetail) -> String {
    let mut s = String::new();
    s.push_str(&format!("# GAP-DOCUMENTED — {register_ref}\n\n"));
    s.push_str(
        "This cell is a documented gap, not a skeleton. It renders this stub\n\
         deliberately: the capability it names is not yet obtainable, and a\n\
         fake skeleton would be a determinism-and-honesty bug.\n\n",
    );
    s.push_str(&format!("- **Register entry:** {register_ref}\n"));
    s.push_str(&format!("- **What it unblocks:** {}\n", d.unblocks));
    s.push_str(&format!("- **What obtaining it takes:** {}\n", d.obtaining));
    s.push_str(&format!("- **Deferred TO-DO:** {}\n", d.todo));
    if !d.chain.is_empty() {
        s.push_str(&format!(
            "- **Prerequisite chain:** {}\n",
            d.chain.join(" → ")
        ));
    }
    s
}

/// Canonical tree hash for determinism checks: sorted
/// `path \0 mode \0 sha256(bytes)` lines, sha256 of the whole.
/// (SHA-256 implemented locally to keep the dependency set small;
/// verified against the system sha256sum in the test suite.)
pub fn tree_hash(files: &[RenderedFile]) -> String {
    let mut acc = String::new();
    for f in files {
        acc.push_str(&format!(
            "{}\u{0}{}\u{0}{}\n",
            f.path,
            if f.exec { "755" } else { "644" },
            sha256_hex(&f.bytes)
        ));
    }
    sha256_hex(acc.as_bytes())
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}
