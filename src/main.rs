//! wannier CLI — non-interactive first (E-6): every operation runs
//! headless from flags/files; prompts happen only on a TTY or with
//! `--interactive`.

use clap::{Parser, Subcommand};
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;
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
