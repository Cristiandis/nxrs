//! `cargo nxrs check`.

use crate::cli::CheckArgs;
use crate::tools::{cargo_switch, run_tool};
use crate::workspace::workspace;

pub fn run(args: CheckArgs) -> Result<(), String> {
    let ws = workspace()?;
    let release = args.profile.use_release(false);
    let mut cmd = cargo_switch("check", &ws, args.profile.target_name(), release)?;
    cmd.current_dir(&ws.root);
    for package in args.package.specs() {
        cmd.arg("-p").arg(package);
    }
    cmd.args(&args.cargo_args);
    run_tool(&mut cmd, "cargo check")
}
