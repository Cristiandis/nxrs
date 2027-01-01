//! `cargo nxrs build`.

use crate::cli::{BuildArgs, NroArgs};
use crate::tools::{abs_path, cargo_switch, current_dir, devkitpro, run_tool, tool};
use crate::workspace::{select_bins, workspace, Bin, Workspace};
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct BuildRequest<'a> {
    pub release: bool,
    pub target: &'a str,
    pub nro: &'a NroArgs,
    pub cargo_args: &'a [String],
    pub cwd: &'a Path,
}

fn compile(ws: &Workspace, req: &BuildRequest, bins: &[Bin]) -> Result<(), String> {
    let mut cmd = cargo_switch("build", ws, req.target, req.release)?;
    cmd.current_dir(&ws.root);
    let mut packages: Vec<&str> = bins.iter().map(|b| b.package.as_str()).collect();
    packages.sort_unstable();
    packages.dedup();
    for package in packages {
        cmd.arg("-p").arg(package);
    }
    cmd.args(req.cargo_args);
    run_tool(&mut cmd, "cargo build")
}

fn make_nro(ws: &Workspace, req: &BuildRequest, bin: &Bin) -> Result<PathBuf, String> {
    let profile = if req.release { "release" } else { "debug" };
    let elf = ws
        .target_dir
        .join(req.target)
        .join(profile)
        .join(&bin.bin);
    if !elf.is_file() {
        return Err(format!("built ELF not found: {}", elf.display()));
    }
    let nro_dir = ws.target_dir.join("nro");
    std::fs::create_dir_all(&nro_dir)
        .map_err(|e| format!("cannot create {}: {e}", nro_dir.display()))?;
    let nacp = nro_dir.join(format!("{}.nacp", bin.bin));
    let nro = nro_dir.join(format!("{}.nro", bin.bin));

    // NACP metadata: CLI flags first, then Cargo package fields, then defaults.
    let title = req.nro.title.as_deref().unwrap_or(&bin.title);
    let author = req.nro.author.as_deref().unwrap_or(&bin.author);
    let version = req.nro.version.as_deref().unwrap_or(&bin.version);
    let mut nacp_cmd = Command::new(tool("nacptool"));
    nacp_cmd
        .current_dir(&ws.root)
        .arg("--create")
        .arg(title)
        .arg(author)
        .arg(version)
        .arg(&nacp);
    if let Some(id) = &req.nro.title_id {
        nacp_cmd.arg(format!("--titleid={id}"));
    }
    run_tool(&mut nacp_cmd, "nacptool")?;

    let icon = match &req.nro.icon {
        Some(path) => {
            let path = abs_path(path, req.cwd);
            if !path.is_file() {
                return Err(format!("icon not found: {}", path.display()));
            }
            Some(path)
        }
        None => {
            let path = devkitpro().join("libnx/default_icon.jpg");
            if path.is_file() {
                Some(path)
            } else {
                None
            }
        }
    };

    let mut nro_cmd = Command::new(tool("elf2nro"));
    nro_cmd
        .current_dir(&ws.root)
        .arg(&elf)
        .arg(&nro)
        .arg(format!("--nacp={}", nacp.display()));
    if let Some(icon) = icon {
        nro_cmd.arg(format!("--icon={}", icon.display()));
    }
    if let Some(dir) = &req.nro.romfs_dir {
        let dir = abs_path(dir, req.cwd);
        nro_cmd.arg(format!("--romfsdir={}", dir.display()));
    }
    if let Some(image) = &req.nro.romfs {
        let image = abs_path(image, req.cwd);
        nro_cmd.arg(format!("--romfs={}", image.display()));
    }
    run_tool(&mut nro_cmd, "elf2nro")?;
    Ok(nro)
}

/// Compiles the selected binaries and creates their NRO files.
pub fn build_selected(
    ws: &Workspace,
    req: &BuildRequest,
    bins: &[Bin],
) -> Result<Vec<PathBuf>, String> {
    compile(ws, req, bins)?;
    let mut out = Vec::with_capacity(bins.len());
    for bin in bins {
        out.push(make_nro(ws, req, bin)?);
    }
    Ok(out)
}

pub fn run(args: BuildArgs) -> Result<(), String> {
    let ws = workspace()?;
    let specs = args.package.specs();
    let bins = select_bins(&ws, &specs)?;
    let cwd = current_dir()?;
    let req = BuildRequest {
        release: args.profile.use_release(true),
        target: args.profile.target_name(),
        nro: &args.nro,
        cargo_args: &args.cargo_args,
        cwd: &cwd,
    };
    let built = build_selected(&ws, &req, &bins)?;
    for nro in built {
        println!("Built {}", nro.display());
    }
    Ok(())
}
