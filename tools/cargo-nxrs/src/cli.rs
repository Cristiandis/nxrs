//! Command line definitions.

use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

/// Rust target triple used for Switch builds.
pub const DEFAULT_TARGET: &str = "aarch64-unknown-none";

/// Build and run Nintendo Switch homebrew in an nxrs workspace.
#[derive(Parser, Debug)]
#[command(name = "cargo-nxrs", bin_name = "cargo nxrs", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Build ELF, NACP and NRO files
    Build(BuildArgs),
    /// Type-check packages for the Switch target
    Check(CheckArgs),
    /// Build and upload with nxlink
    Run(RunArgs),
    /// Remove build output
    Clean(CleanArgs),
    /// Check devkitPro and Rust setup
    Doctor,
    /// Create a new nxrs workspace from a template
    New(NewArgs),
}

#[derive(Args, Debug)]
pub struct NewArgs {
    /// Name of the new project and its folder
    #[arg(value_name = "NAME")]
    pub name: String,
}

#[derive(Args, Debug, Clone)]
pub struct PackageArgs {
    /// Package or binary to build (default: every binary)
    #[arg(value_name = "PACKAGE")]
    pub packages: Vec<String>,
    /// Package or binary to build (can repeat)
    #[arg(short = 'p', long = "package", value_name = "NAME")]
    pub package_flags: Vec<String>,
}

impl PackageArgs {
    /// Positional and `-p` package names together.
    pub fn specs(&self) -> Vec<String> {
        self.packages
            .iter()
            .chain(&self.package_flags)
            .cloned()
            .collect()
    }
}

#[derive(Args, Debug, Clone)]
pub struct ProfileArgs {
    /// Use the dev profile
    #[arg(long, conflicts_with = "release")]
    pub debug: bool,
    /// Use the release profile
    #[arg(long)]
    pub release: bool,
    /// Build with the Rust standard library
    #[arg(long, conflicts_with = "target")]
    pub std: bool,
    /// Rust target triple
    #[arg(long, default_value = DEFAULT_TARGET, value_name = "TRIPLE")]
    pub target: String,
}

impl ProfileArgs {
    /// The name of the target, which is also its output folder.
    pub fn target_name(&self) -> &str {
        if self.std {
            crate::switch_std::TARGET
        } else {
            &self.target
        }
    }

    /// The release flag, falling back to the command default.
    pub fn use_release(&self, default_release: bool) -> bool {
        if self.debug {
            false
        } else if self.release {
            true
        } else {
            default_release
        }
    }
}

#[derive(Args, Debug, Clone)]
pub struct NroArgs {
    /// Icon file (default: devkitPro default_icon.jpg)
    #[arg(long, value_name = "PATH")]
    pub icon: Option<PathBuf>,
    /// Application title for the NACP
    #[arg(long, value_name = "TEXT")]
    pub title: Option<String>,
    /// Application author for the NACP
    #[arg(long, value_name = "TEXT")]
    pub author: Option<String>,
    /// Application version for the NACP
    #[arg(long, value_name = "TEXT")]
    pub version: Option<String>,
    /// Application title ID
    #[arg(long = "title-id", value_name = "HEX")]
    pub title_id: Option<String>,
    /// Directory to build and embed as RomFS
    #[arg(long = "romfs-dir", value_name = "DIR")]
    pub romfs_dir: Option<PathBuf>,
    /// RomFS image to embed
    #[arg(long, value_name = "IMAGE")]
    pub romfs: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct BuildArgs {
    #[command(flatten)]
    pub package: PackageArgs,
    #[command(flatten)]
    pub profile: ProfileArgs,
    #[command(flatten)]
    pub nro: NroArgs,
    /// Extra arguments passed to cargo build
    #[arg(last = true, value_name = "CARGO_ARGS")]
    pub cargo_args: Vec<String>,
}

#[derive(Args, Debug)]
pub struct CheckArgs {
    #[command(flatten)]
    pub package: PackageArgs,
    #[command(flatten)]
    pub profile: ProfileArgs,
    /// Extra arguments passed to cargo check
    #[arg(last = true, value_name = "CARGO_ARGS")]
    pub cargo_args: Vec<String>,
}

#[derive(Args, Debug)]
pub struct RunArgs {
    #[command(flatten)]
    pub package: PackageArgs,
    #[command(flatten)]
    pub profile: ProfileArgs,
    #[command(flatten)]
    pub nro: NroArgs,
    /// Switch address for nxlink
    #[arg(long, value_name = "IP")]
    pub address: Option<String>,
    /// Do not start the nxlink log server
    #[arg(long)]
    pub no_server: bool,
    /// Extra arguments passed to cargo build
    #[arg(last = true, value_name = "CARGO_ARGS")]
    pub cargo_args: Vec<String>,
}

#[derive(Args, Debug)]
pub struct CleanArgs {
    /// Extra arguments passed to cargo clean (after `--`)
    #[arg(last = true, value_name = "CARGO_ARGS")]
    pub cargo_args: Vec<String>,
}
