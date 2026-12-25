//! `cargo nxrs clean`.

use crate::cli::CleanArgs;
use crate::tools::{cargo_bin, run_tool};
use crate::workspace::workspace;
use std::process::Command;

pub fn run(args: CleanArgs) -> Result<(), String> {
    let ws = workspace()?;
    let mut cmd = Command::new(cargo_bin());
    cmd.current_dir(&ws.root)
        .arg("clean")
        .args(&args.cargo_args);
    run_tool(&mut cmd, "cargo clean")
}
