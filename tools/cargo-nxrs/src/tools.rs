//! devkitPro and Cargo tool helpers.

use crate::switch_std;
use crate::workspace::Workspace;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

const BUILD_STD: &str = "core,alloc";

pub fn cargo_bin() -> String {
    env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// Creates a cargo command for the Switch target with build-std options.
pub fn cargo_switch(
    subcommand: &str,
    ws: &Workspace,
    target: &str,
    release: bool,
) -> Result<Command, String> {
    let mut cmd = Command::new(cargo_bin());
    cmd.env("RUSTC_BOOTSTRAP", "1").arg(subcommand);
    if target == switch_std::TARGET {
        switch_std::configure(&mut cmd, &ws.target_dir)?;
    } else {
        cmd.arg("--target")
            .arg(target)
            .arg(format!("-Zbuild-std={BUILD_STD}"));
    }
    if release {
        cmd.arg("--release");
    }
    Ok(cmd)
}

pub fn current_dir() -> Result<PathBuf, String> {
    env::current_dir().map_err(|e| format!("cannot get current directory: {e}"))
}

pub fn devkitpro() -> PathBuf {
    if let Some(p) = env::var_os("DEVKITPRO") {
        return PathBuf::from(p);
    }
    if cfg!(windows) {
        PathBuf::from("C:\\devkitPro")
    } else {
        PathBuf::from("/opt/devkitpro")
    }
}

pub fn find_tool(name: &str) -> Option<PathBuf> {
    let mut candidates = vec![name.to_string()];
    if cfg!(windows) && !name.ends_with(".exe") {
        candidates.push(format!("{name}.exe"));
    }
    for cand in &candidates {
        let direct = devkitpro().join("tools/bin").join(cand);
        if direct.is_file() {
            return Some(direct);
        }
    }
    let path = env::var_os("PATH")?;
    for dir in env::split_paths(&path) {
        for cand in &candidates {
            let candidate = dir.join(cand);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub fn tool(name: &str) -> PathBuf {
    find_tool(name).unwrap_or_else(|| devkitpro().join("tools/bin").join(name))
}

pub fn run_tool(cmd: &mut Command, label: &str) -> Result<(), String> {
    let status = cmd
        .status()
        .map_err(|e| format!("failed to run {label}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{label} failed ({status})"))
    }
}

pub fn abs_path(path: &Path, cwd: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    }
}
