//! Cargo workspace metadata.

use crate::tools::cargo_bin;
use serde::Deserialize;
use std::path::PathBuf;
use std::process::Command;

#[derive(Clone)]
pub struct Bin {
    pub package: String,
    pub bin: String,
    pub title: String,
    pub author: String,
    pub version: String,
}

pub struct Workspace {
    pub root: PathBuf,
    pub target_dir: PathBuf,
    pub bins: Vec<Bin>,
}

#[derive(Deserialize)]
struct Metadata {
    workspace_root: String,
    target_directory: String,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    description: Option<String>,
    #[serde(default)]
    authors: Vec<String>,
    #[serde(default)]
    targets: Vec<Target>,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    #[serde(default)]
    kind: Vec<String>,
}

/// Reads `cargo metadata --no-deps` for the current workspace.
pub fn workspace() -> Result<Workspace, String> {
    let output = Command::new(cargo_bin())
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .output()
        .map_err(|e| format!("failed to run cargo metadata: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed:\n{}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| "cargo metadata output is not UTF-8".to_string())?;
    let metadata: Metadata =
        serde_json::from_str(&text).map_err(|e| format!("invalid cargo metadata: {e}"))?;

    let mut bins = Vec::new();
    for pkg in metadata.packages {
        let title = pkg
            .description
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(pkg.name.as_str())
            .to_string();
        let author = pkg
            .authors
            .first()
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| "nxrs".to_string());
        for target in pkg.targets {
            if !target.kind.iter().any(|kind| kind == "bin") {
                continue;
            }
            bins.push(Bin {
                package: pkg.name.clone(),
                bin: target.name,
                title: title.clone(),
                author: author.clone(),
                version: pkg.version.clone(),
            });
        }
    }
    Ok(Workspace {
        root: PathBuf::from(metadata.workspace_root),
        target_dir: PathBuf::from(metadata.target_directory),
        bins,
    })
}

/// Finds the binary targets selected by the package arguments.
pub fn select_bins(ws: &Workspace, specs: &[String]) -> Result<Vec<Bin>, String> {
    if ws.bins.is_empty() {
        return Err("no binary packages found in this workspace".to_string());
    }
    if specs.is_empty() {
        return Ok(ws.bins.clone());
    }
    let mut selected: Vec<Bin> = Vec::new();
    for spec in specs {
        let mut matched = false;
        for bin in &ws.bins {
            if &bin.package == spec || &bin.bin == spec {
                matched = true;
                if !selected
                    .iter()
                    .any(|b| b.package == bin.package && b.bin == bin.bin)
                {
                    selected.push(bin.clone());
                }
            }
        }
        if !matched {
            let names: Vec<String> = ws.bins.iter().map(|b| b.package.clone()).collect();
            return Err(format!(
                "no binary target matches `{spec}` (available: {})",
                names.join(", ")
            ));
        }
    }
    Ok(selected)
}
