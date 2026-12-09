//! wannier CLI — non-interactive first (E-6): every operation runs
//! headless from flags/files; prompts happen only on a TTY or with
//! `--interactive`.

use clap::{Parser, Subcommand};
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;
use wannier::catalogue::{self, Store};
use wannier::error::WnrError;
use wannier::exit;
use wannier::ops::{self, CommonOpts};

#[derive(Parser)]
#[command(
    name = "wannier",
    version,
    about = "Estate scaffolder (deterministic copy/update/verify)"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Copy a template into a new project.
    Copy {
        /// Template source: path or git URL, optionally //subdir.
        src: String,
        /// Destination directory.
        dst: PathBuf,
        #[arg(long)]
        r#ref: Option<String>,
        #[arg(long)]
        force: bool,
        #[command(flatten)]
        common: Common,
    },
    /// Smart-update a generated project (3-way merge, .rej conflicts).
    Update {
        #[arg(default_value = ".")]
        dst: PathBuf,
        #[arg(long)]
        r#ref: Option<String>,
        #[command(flatten)]
        common: Common,
    },
    /// Re-render over a project, discarding local edits on templated paths.
    Recopy {
        #[arg(default_value = ".")]
        dst: PathBuf,
        #[arg(long)]
        r#ref: Option<String>,
        #[command(flatten)]
        common: Common,
    },
    /// Report whether a newer template version exists.
    CheckUpdate {
        #[arg(default_value = ".")]
        dst: PathBuf,
        #[arg(long)]
        quiet: bool,
        #[arg(long)]
        json: bool,
    },
    /// Drift gate: re-render the recorded template and tree-diff.
    Verify {
        #[arg(default_value = ".")]
        dst: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Scaffold an estate cell by address: <lang> or <lang>/<framework>/<use-case>.
    Scaffold {
        address: String,
        dst: PathBuf,
        /// Language-repo root (wannier tree). Repeatable.
        #[arg(long = "repo-root")]
        repo_roots: Vec<PathBuf>,
        #[arg(long)]
        force: bool,
        #[command(flatten)]
        common: Common,
    },
    /// Serve the cell catalogue as an MCP server (stdio,
    /// modern era only, 2026-07-28).
    Serve {
        /// Catalogue root (the directory carrying
        /// catalogue.yml). Default: $WANNIER_ROOT, else the
        /// nearest ancestor of the working directory
        /// carrying catalogue.yml.
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Catalogue operations — the hand surface over the
    /// same store the MCP tools serve.
    Catalogue {
        /// Catalogue root (as for `serve`).
        #[arg(long)]
        root: Option<PathBuf>,
        #[command(subcommand)]
        op: CatCmd,
    },
}

#[derive(Subcommand)]
enum CatCmd {
    /// List catalogue entries (index view by default;
    /// --full for the full summaries); optional family filter.
    List {
        #[arg(long)]
        family: Option<String>,
        #[arg(long)]
        full: bool,
    },
    /// Fetch one enrolled cell document, freeze-verified.
    Get { id: String },
    /// Validate an enrolled id, or a document JSON file.
    Validate {
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        document: Option<PathBuf>,
    },
    /// Bind a cell to an answers JSON file and render it
    /// in memory; prints the resolved-scaffold/1 plan.
    Resolve {
        id: String,
        #[arg(long)]
        answers: Option<PathBuf>,
    },
    /// Governed enrolment from a document JSON file plus
    /// a provenance JSON file.
    Enrol {
        #[arg(long)]
        document: PathBuf,
        #[arg(long = "content-label")]
        content_label: String,
        #[arg(long)]
        provenance: PathBuf,
    },
}

#[derive(clap::Args)]
struct Common {
    /// Answer override k=v (repeatable; highest precedence).
    #[arg(long = "data", value_parser = parse_data)]
    data: Vec<(String, String)>,
    /// YAML file of answers.
    #[arg(long = "answers")]
    answers: Option<PathBuf>,
    /// YAML file of answers (alias class of --answers).
    #[arg(long = "data-file")]
    data_file: Option<PathBuf>,
    /// Take all defaults silently.
    #[arg(long)]
    defaults: bool,
    /// Suppress template tasks.
    #[arg(long = "no-tasks", alias = "skip-tasks")]
    no_tasks: bool,
    #[arg(long)]
    json: bool,
    #[arg(long, conflicts_with = "no_interactive")]
    interactive: bool,
    #[arg(long)]
    no_interactive: bool,
}

fn parse_data(s: &str) -> Result<(String, String), String> {
    match s.split_once('=') {
        Some((k, v)) if !k.is_empty() => Ok((k.to_string(), v.to_string())),
        _ => Err(format!("--data expects k=v, got `{s}`")),
    }
}

impl Common {
    fn into_opts(self) -> CommonOpts {
        let interactive = if self.interactive {
            true
        } else if self.no_interactive {
            false
        } else {
            std::io::stdin().is_terminal()
        };
        let mut data_files = Vec::new();
        if let Some(a) = self.answers {
            data_files.push(a);
        }
        if let Some(d) = self.data_file {
            data_files.push(d);
        }
        CommonOpts {
            data: self.data,
            data_files,
            defaults: self.defaults,
            interactive,
            no_tasks: self.no_tasks,
            json: self.json,
        }
    }
}

fn run() -> (u8, Option<String>) {
    let cli = Cli::parse();
    let result = match cli.cmd {
        Cmd::Copy {
            src,
            dst,
            r#ref,
            force,
            common,
        } => {
            let json = common.json;
            ops::op_copy(&src, &dst, r#ref.as_deref(), force, &common.into_opts()).map(
                |(r, code)| {
                    r.emit(json);
                    code
                },
            )
        }
        Cmd::Update { dst, r#ref, common } => {
            let json = common.json;
            ops::op_update(&dst, r#ref.as_deref(), &common.into_opts()).map(|(r, code)| {
                r.emit(json);
                code
            })
        }
        Cmd::Recopy { dst, r#ref, common } => {
            let json = common.json;
            ops::op_recopy(&dst, r#ref.as_deref(), &common.into_opts()).map(|(r, code)| {
                r.emit(json);
                code
            })
        }
        Cmd::Serve { root } => serve_cmd(root),
        Cmd::Catalogue { root, op } => catalogue_cmd(root, op),
        Cmd::CheckUpdate { dst, quiet, json } => ops::op_check_update(&dst).map(|(r, code)| {
            if !quiet {
                r.emit(json);
            }
            code
        }),
        Cmd::Verify { dst, json } => {
            let opts = CommonOpts {
                data: Vec::new(),
                data_files: Vec::new(),
                defaults: true,
                interactive: false,
                no_tasks: false,
                json,
            };
            ops::op_verify(&dst, &opts).map(|(r, code)| {
                r.emit(json);
                code
            })
        }
        Cmd::Scaffold {
            address,
            dst,
            repo_roots,
            force,
            common,
        } => {
            let json = common.json;
            let roots = if repo_roots.is_empty() {
                let home = std::env::var("HOME").unwrap_or_default();
                vec![PathBuf::from(format!("{home}/.GH/Qompass/wannier"))]
            } else {
                repo_roots
            };
            ops::op_scaffold(&address, &dst, &roots, force, &common.into_opts()).map(|(r, code)| {
                r.emit(json);
                code
            })
        }
    };
    match result {
        Ok(code) => (code, None),
        Err(e) => (e.code, Some(e.message)),
    }
}

fn main() -> ExitCode {
    let (code, err) = run();
    if let Some(msg) = err {
        eprintln!("wannier: {msg}");
        return ExitCode::from(if code == 0 { exit::FAILURE } else { code });
    }
    ExitCode::from(code)
}

// ------------------------------------------------------ catalogue surface
//
// The hand surface over the catalogue store: `serve`
// (the MCP code surface's host) and the `catalogue`
// verbs, which execute exactly the store operations the
// five MCP tools dispatch to.

fn wnr(e: WnrError) -> wannier::Werr {
    wannier::Werr::broken(e.to_string())
}

fn read_json(path: &std::path::Path) -> Result<serde_json::Value, wannier::Werr> {
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

fn print_json(payload: &serde_json::Value) -> u8 {
    println!(
        "{}",
        serde_json::to_string_pretty(payload).unwrap_or_default()
    );
    exit::OK
}

fn serve_cmd(root: Option<PathBuf>) -> Result<u8, wannier::Werr> {
    let root = catalogue::find_root(root.as_deref()).map_err(wnr)?;
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(wannier::mcp::run(&root)).map_err(wnr)?;
    Ok(exit::OK)
}

fn catalogue_cmd(root: Option<PathBuf>, op: CatCmd) -> Result<u8, wannier::Werr> {
    let root = catalogue::find_root(root.as_deref()).map_err(wnr)?;
    let mut store = Store::load(&root).map_err(wnr)?;
    let payload = match op {
        CatCmd::List { family, full } => store
            .list(
                family.as_deref(),
                if full {
                    catalogue::ListView::Full
                } else {
                    catalogue::ListView::Index
                },
            )
            .map_err(wnr)?,
        CatCmd::Get { id } => {
            let (entry, document) = store.get_document(&id).map_err(wnr)?;
            serde_json::json!({
                "id": entry.id,
                "family": entry.family,
                "format": entry.format(),
                "sha256": entry.freeze,
                "content_label": entry.content_label,
                "provenance": entry.provenance_json(),
                "document": document,
            })
        }
        CatCmd::Validate { id, document } => match (id, document) {
            (Some(id), None) => store.validate_by_id(&id).map_err(wnr)?,
            (None, Some(path)) => {
                let doc = read_json(&path)?;
                let (id, format, family, freeze) =
                    catalogue::validate_document(&doc).map_err(wnr)?;
                serde_json::json!({
                    "id": id,
                    "format": format,
                    "family": family,
                    "freeze_sha256": freeze,
                    "valid": true,
                })
            }
            _ => {
                return Err(wannier::Werr::failure(
                    "pass exactly one of --id or --document",
                ))
            }
        },
        CatCmd::Resolve { id, answers } => {
            let answers = match answers {
                Some(path) => read_json(&path)?
                    .as_object()
                    .cloned()
                    .ok_or_else(|| wannier::Werr::failure("answers file must be a JSON object"))?,
                None => serde_json::Map::new(),
            };
            store
                .resolve(&id, &answers, &serde_json::Map::new())
                .map_err(wnr)?
        }
        CatCmd::Enrol {
            document,
            content_label,
            provenance,
        } => {
            let doc = read_json(&document)?;
            let prov = read_json(&provenance)?;
            let outcome = store.enrol(&doc, &content_label, &prov).map_err(wnr)?;
            serde_json::json!({
                "id": outcome.id,
                "family": outcome.family,
                "format": outcome.format,
                "freeze_sha256": outcome.freeze_sha256,
                "status": "enrolled",
                "fulfilled_pending": outcome.fulfilled_pending,
            })
        }
    };
    Ok(print_json(&payload))
}
