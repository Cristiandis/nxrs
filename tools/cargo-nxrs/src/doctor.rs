//! `cargo nxrs doctor`.

use crate::cli::DEFAULT_TARGET;
use crate::tools::{devkitpro, find_tool};
use crate::workspace::workspace;
use std::process::Command;

fn report(label: &str, ok: bool, detail: &str, required: bool, failed: &mut bool) {
    if ok {
        println!("ok      {label}: {detail}");
    } else if required {
        println!("missing {label}: {detail}");
        *failed = true;
    } else {
        println!("warn    {label}: {detail}");
    }
}

pub fn run() -> Result<(), String> {
    let mut failed = false;
    let dkp = devkitpro();
    report(
        "devkitPro",
        dkp.is_dir(),
        &dkp.display().to_string(),
        true,
        &mut failed,
    );
    for (name, required) in [
        ("nacptool", true),
        ("elf2nro", true),
        ("uam", false),
        ("nxlink", false),
    ] {
        match find_tool(name) {
            Some(path) => report(name, true, &path.display().to_string(), required, &mut failed),
            None => report(name, false, "not found", required, &mut failed),
        }
    }
    match Command::new("rustc").arg("--version").output() {
        Ok(out) if out.status.success() => report(
            "rustc",
            true,
            String::from_utf8_lossy(&out.stdout).trim(),
            true,
            &mut failed,
        ),
        _ => report("rustc", false, "not runnable", true, &mut failed),
    }
    let target_ok = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .output()
        .map(|out| {
            out.status.success()
                && String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .any(|line| line.trim() == DEFAULT_TARGET)
        })
        .unwrap_or(false);
    let target_hint = format!("run `rustup target add {DEFAULT_TARGET}`");
    report(
        "target",
        target_ok,
        if target_ok { DEFAULT_TARGET } else { &target_hint },
        true,
        &mut failed,
    );
    let src_ok = Command::new("rustup")
        .args(["component", "list", "--installed"])
        .output()
        .map(|out| {
            out.status.success()
                && String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .any(|line| line.starts_with("rust-src"))
        })
        .unwrap_or(false);
    report(
        "rust-src",
        src_ok,
        if src_ok {
            "installed"
        } else {
            "run `rustup component add rust-src`"
        },
        true,
        &mut failed,
    );
    if let Ok(ws) = workspace() {
        println!("ok      workspace: {}", ws.root.display());
        let linker = ws.root.join("scripts/nx-linker.sh");
        report(
            "linker",
            linker.is_file(),
            &linker.display().to_string(),
            false,
            &mut failed,
        );
    } else {
        println!("warn    workspace: not inside a Cargo workspace");
    }
    if failed {
        Err("some required tools are missing".to_string())
    } else {
        Ok(())
    }
}
