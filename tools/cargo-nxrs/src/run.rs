//! `cargo nxrs run`.

use crate::build::{BuildRequest, build_selected};
use crate::cli::RunArgs;
use crate::tools::{current_dir, run_tool, tool};
use crate::workspace::{select_bins, workspace};
use std::process::Command;

pub fn run(args: RunArgs) -> Result<(), String> {
    let ws = workspace()?;
    let specs = args.package.specs();
    let bins = if specs.is_empty() {
        if ws.bins.len() == 1 {
            ws.bins.clone()
        } else {
            let names: Vec<String> = ws.bins.iter().map(|b| b.package.clone()).collect();
            return Err(format!(
                "specify a package to run (available: {})",
                names.join(", ")
            ));
        }
    } else {
        select_bins(&ws, &specs)?
    };
    if bins.len() != 1 {
        let names: Vec<String> = bins.iter().map(|b| b.bin.clone()).collect();
        return Err(format!(
            "`run` needs one binary, but the selection has: {}",
            names.join(", ")
        ));
    }
    let cwd = current_dir()?;
    let req = BuildRequest {
        release: args.profile.use_release(true),
        target: args.profile.target_name(),
        nro: &args.nro,
        cargo_args: &args.cargo_args,
        cwd: &cwd,
    };
    let built = build_selected(&ws, &req, &bins)?;
    let nro = &built[0];
    println!("Built {}", nro.display());
    let mut cmd = Command::new(tool("nxlink"));
    cmd.current_dir(&ws.root);
    if let Some(address) = &args.address {
        cmd.arg("-a").arg(address);
    }
    if !args.no_server {
        cmd.arg("-s");
    }
    cmd.arg(nro);
    run_tool(&mut cmd, "nxlink")
}
