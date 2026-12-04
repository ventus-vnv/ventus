use std::path::Path;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use knowledge_architect::cli;
use knowledge_architect_gates::{project_root, rust_project, Checker, GatesArgs};

// Ties this crate's build to its checkout.
const _: Option<&str> = option_env!("VENTUS_CHECKOUT");

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run every gate a branch must pass before it merges.
    Gates(GatesArgs),
    /// The knowledge-architect checker, at the version this crate pins.
    Klarch {
        #[command(subcommand)]
        command: cli::Command,
    },
    /// The hand mutation: apply one mutation you write and run a command against it, or restore
    /// a run that was killed.
    Mutate {
        #[command(subcommand)]
        command: knowledge_architect_mutate::MutateCommand,
    },
    /// Write the protocol's JSON Schema and reference document, generated from the types of
    /// ventus-protocol, into crates/protocol/reference/, by running the test `reference` of
    /// ventus-protocol with VENTUS_PROTOCOL_REFERENCE=write, which switches the test that checks
    /// the committed files to writing them.
    ProtocolReference,
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Gates(args) => {
            let cwd = std::env::current_dir().expect("a working directory");
            let Some(root) = project_root(&cwd, knowledge_architect::MANIFEST_NAME) else {
                eprintln!("xtask: not inside the project");
                return ExitCode::from(2);
            };
            let checker = Checker {
                package: "xtask",
                prefix: &["klarch"],
            };
            knowledge_architect_gates::run(&root, &rust_project(checker, "origin/main"), &args)
        }
        Command::Klarch { command } => {
            let own = Path::new(env!("CARGO_MANIFEST_DIR"));
            let libraries = [
                cli::this_library(),
                cli::Library {
                    crate_dir: own.to_path_buf(),
                    package: env!("CARGO_PKG_NAME"),
                },
            ];
            let packages = [env!("CARGO_PKG_NAME")];
            // `init` creates the project the other commands locate, so it goes first.
            let outcome = match command {
                cli::Command::Init(args) => cli::init(args, &libraries, &packages, &[own], &mut []),
                command => cli::locate().and_then(|manifest| {
                    cli::refuse_a_foreign_build(manifest.root(), &libraries, &packages)?;
                    cli::refuse_another_version(&manifest, &[own])?;
                    cli::run(command, &manifest, &[own], &mut [])
                }),
            };
            outcome.unwrap_or_else(|e| {
                eprintln!("error: {e}");
                ExitCode::from(2)
            })
        }
        Command::Mutate { command } => {
            let cwd = std::env::current_dir().expect("a working directory");
            let Some(root) = project_root(&cwd, knowledge_architect::MANIFEST_NAME) else {
                eprintln!("xtask: not inside the project");
                return ExitCode::from(2);
            };
            knowledge_architect_mutate::run(&root, &command)
        }
        Command::ProtocolReference => {
            // The generator runs as the test that checks the committed files, so that the files
            // are written by the same code that judges them, from the types of the package as it
            // builds; the variable switches that test from checking to writing.
            let status = std::process::Command::new(env!("CARGO"))
                .args(["test", "-p", "ventus-protocol", "--test", "reference"])
                .env("VENTUS_PROTOCOL_REFERENCE", "write")
                .status();
            match status {
                Ok(status) if status.success() => ExitCode::SUCCESS,
                Ok(_) => ExitCode::FAILURE,
                Err(e) => {
                    eprintln!("xtask: cargo did not start: {e}");
                    ExitCode::from(2)
                }
            }
        }
    }
}
