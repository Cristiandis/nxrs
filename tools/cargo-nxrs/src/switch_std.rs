//! Support for `--std`: building apps with the Rust standard library.
//!
//! `std` and the `libc` crate know an operating system called `horizon`, but
//! their C definitions are for the Nintendo 3DS. With those, programs compile
//! and then read garbage from calls such as `stat` and `readdir`. Cargo cannot
//! patch the dependencies of `std`, so this tool also acts as a compiler
//! wrapper: it compiles every `libc` crate for the Switch from a copy that has
//! the right definitions.

use std::collections::hash_map::DefaultHasher;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::hash::{Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The name of the target, its file and its output folder.
pub const TARGET: &str = "aarch64-nintendo-switch";

const TARGET_JSON: &str = include_str!("../switch-std/aarch64-nintendo-switch.json");
const LIBC: &str = include_str!("../switch-std/libc_newlib.rs");
const LINKER: &str = include_str!("../template/nx-linker.sh.tmpl");

/// Set for the compiler wrapper: the folder for patched sources.
const WRAPPER_DIR: &str = "NXRS_WRAPPER_DIR";
/// The wrapper that the user had configured, such as `sccache`.
const NEXT_WRAPPER: &str = "NXRS_NEXT_RUSTC_WRAPPER";

fn write_if_changed(path: &Path, contents: &str) -> io::Result<()> {
    // Cargo rebuilds everything when the target file changes.
    if fs::read_to_string(path).is_ok_and(|old| old == contents) {
        return Ok(());
    }
    fs::write(path, contents)
}

fn hash(value: impl Hash) -> String {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Writes the target files and sets up `cmd` to build with `std`.
pub fn configure(cmd: &mut Command, target_dir: &Path) -> Result<(), String> {
    let dir = target_dir.join("nxrs-std");
    let target = dir.join(format!("{TARGET}.json"));
    let linker = dir.join("nx-linker.sh");
    write_files(&dir, &target, &linker)
        .map_err(|e| format!("cannot write the std target to {}: {e}", dir.display()))?;
    let this = env::current_exe().map_err(|e| format!("cannot find cargo-nxrs: {e}"))?;
    if let Some(next) = env::var_os("RUSTC_WRAPPER").filter(|next| !next.is_empty()) {
        cmd.env(NEXT_WRAPPER, next);
    }
    cmd.env("RUSTC_WRAPPER", this)
        .env(WRAPPER_DIR, &dir)
        .arg("--target")
        .arg(target)
        .args([
            "-Zjson-target-spec",
            "-Zbuild-std=std,panic_abort",
            // Without unwinding and backtraces, which need symbol files.
            "-Zbuild-std-features=",
        ]);
    Ok(())
}

fn write_files(dir: &Path, target: &Path, linker: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let linker_json = linker
        .display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    // Cargo does not see changes of the patched libc, but it does see changes
    // of this file.
    let description = format!("Nintendo Switch with libnx (definitions {})", hash(LIBC));
    let json = TARGET_JSON
        .replace("{{linker}}", &linker_json)
        .replace("{{description}}", &description);
    write_if_changed(target, &json)?;
    write_if_changed(linker, LINKER)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(linker, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

/// Runs the compiler if Cargo started this program as a compiler wrapper.
///
/// Returns the exit code, or `None` for a normal start.
pub fn run_as_wrapper() -> Option<i32> {
    let dir = PathBuf::from(env::var_os(WRAPPER_DIR)?);
    let mut args: Vec<OsString> = env::args_os().skip(1).collect();
    // `cargo nxrs` inside a build script, for example, is not a compiler call.
    let compiler = PathBuf::from(args.first()?);
    if !compiler.file_stem()?.to_str()?.contains("rustc") {
        return None;
    }
    if is_switch_libc(&args)
        && let Err(message) = use_patched_libc(&mut args, &dir)
    {
        eprintln!("error: {message}");
        return Some(1);
    }
    if let Some(next) = env::var_os(NEXT_WRAPPER) {
        args.insert(0, next);
    }
    match Command::new(&args[0]).args(&args[1..]).status() {
        Ok(status) => Some(status.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("error: cannot run {}: {e}", args[0].display());
            Some(1)
        }
    }
}

fn is_switch_libc(args: &[OsString]) -> bool {
    let value = |name: &str| {
        let at = args.iter().position(|arg| arg == name)?;
        args.get(at + 1)?.to_str()
    };
    value("--crate-name") == Some("libc") && value("--target").is_some_and(|t| t.contains(TARGET))
}

fn use_patched_libc(args: &mut [OsString], dir: &Path) -> Result<(), String> {
    let source = args
        .iter_mut()
        .find(|arg| Path::new(arg).ends_with("src/lib.rs"))
        .ok_or("cannot find the source of the libc crate")?;
    let original = Path::new(source).to_path_buf();
    // Cargo runs the compiler in the folder that relative paths start from.
    let package = original
        .parent()
        .and_then(Path::parent)
        .unwrap_or(Path::new(""));
    if !package.join("src/unix/newlib/mod.rs").is_file() {
        return Err(format!(
            "this version of the libc crate is not supported with --std ({}). \
             Try `cargo update -p libc`.",
            package.display()
        ));
    }
    let name = package
        .file_name()
        .unwrap_or("libc".as_ref())
        .display()
        .to_string();
    let copy = dir.join(format!("{name}-{}", hash((package, LIBC))));
    if !copy.is_dir() {
        // Two compilers can get here at once, so the copy appears in one step.
        let partial = dir.join(format!("{name}-{}.tmp", std::process::id()));
        let made = copy_dir(&package.join("src"), &partial.join("src"))
            .and_then(|()| fs::write(partial.join("src/unix/newlib/mod.rs"), LIBC));
        made.map_err(|e| format!("cannot copy the libc crate: {e}"))?;
        if fs::rename(&partial, &copy).is_err() {
            let _ = fs::remove_dir_all(&partial);
            if !copy.is_dir() {
                return Err(format!("cannot create {}", copy.display()));
            }
        }
    }
    *source = copy.join("src/lib.rs").into_os_string();
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::write(target, fs::read(entry.path())?)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn only_the_switch_libc_is_patched() {
        let target = "/app/target/nxrs-std/aarch64-nintendo-switch.json";
        let switch = ["rustc", "--crate-name", "libc", "--target", target];
        assert!(is_switch_libc(&args(&switch)));
        // Build scripts use the libc of the computer.
        assert!(!is_switch_libc(&args(&["rustc", "--crate-name", "libc"])));
        let other = ["rustc", "--crate-name", "libc_extra", "--target", target];
        assert!(!is_switch_libc(&args(&other)));
    }

    #[test]
    fn target_file_is_valid_json() {
        let dir = env::temp_dir().join(format!("nxrs-std-test-{}", std::process::id()));
        let target = dir.join("target.json");
        let linker = dir.join("a \"quoted\" linker.sh");
        write_files(&dir, &target, &linker).unwrap();
        let text = fs::read_to_string(&target).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["linker"], linker.to_str().unwrap());
        assert_eq!(json["tls-model"], "emulated");
    }
}
