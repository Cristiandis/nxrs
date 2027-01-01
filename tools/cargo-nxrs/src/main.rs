//! `cargo nxrs`: build and run Nintendo Switch homebrew in an nxrs workspace.

mod build;
mod check;
mod cli;
mod clean;
mod doctor;
mod new;
mod run;
mod switch_std;
mod tools;
mod workspace;

use clap::Parser;
use cli::{Cli, Command};
use std::process::ExitCode;

fn main() -> ExitCode {
    if let Some(code) = switch_std::run_as_wrapper() {
        return ExitCode::from(code.clamp(0, 255) as u8);
    }
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // Cargo passes the subcommand name as the first argument.
    if args.first().map(String::as_str) == Some("nxrs") {
        args.remove(0);
    }
    let cli = Cli::parse_from(std::iter::once("cargo nxrs".to_string()).chain(args));
    let result = match cli.command {
        Command::Build(args) => build::run(args),
        Command::Check(args) => check::run(args),
        Command::Run(args) => run::run(args),
        Command::Clean(args) => clean::run(args),
        Command::Doctor => doctor::run(),
        Command::New(args) => new::run(args),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(1)
        }
    }
}
