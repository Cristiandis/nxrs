//! `cargo nxrs new`.

use crate::cli::NewArgs;
use std::env;
use std::fs;
use std::io;
use std::path::Path;

const ROOT_CARGO: &str = include_str!("../template/Cargo.toml.tmpl");
const APP_CARGO: &str = include_str!("../template/app_Cargo.toml.tmpl");
const MAIN_RS: &str = include_str!("../template/main.rs.tmpl");
const CONFIG: &str = include_str!("../template/config.toml.tmpl");
const GITIGNORE: &str = include_str!("../template/gitignore.tmpl");
const LINKER: &str = include_str!("../template/nx-linker.sh.tmpl");

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("project name must not be empty".to_string());
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap();
    if !(first.is_ascii_alphabetic() || first == '_') {
        return Err(format!(
            "invalid project name `{name}`: use letters, digits, `-`, or `_`, and start with a letter"
        ));
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(format!(
            "invalid project name `{name}`: use only letters, digits, `-`, or `_`"
        ));
    }
    Ok(())
}

fn write_file(path: &Path, contents: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, contents)
}

fn generate(dir: &Path, name: &str) -> io::Result<()> {
    let root_cargo = ROOT_CARGO.replace("{{name}}", name);
    let app_cargo = APP_CARGO.replace("{{name}}", name);
    let main_rs = MAIN_RS.replace("{{name}}", name);

    write_file(&dir.join("Cargo.toml"), &root_cargo)?;
    write_file(&dir.join(".gitignore"), GITIGNORE)?;
    write_file(&dir.join(".cargo/config.toml"), CONFIG)?;
    write_file(&dir.join("scripts/nx-linker.sh"), LINKER)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            dir.join("scripts/nx-linker.sh"),
            fs::Permissions::from_mode(0o755),
        )?;
    }
    #[cfg(windows)]
    {
        // On Windows the file mode cannot be set; MSYS2 detects executability
        // by the .sh extension when run from an MSYS2 shell.
    }
    write_file(&dir.join(name).join("Cargo.toml"), &app_cargo)?;
    write_file(&dir.join(name).join("src/main.rs"), &main_rs)?;
    Ok(())
}

pub fn run(args: NewArgs) -> Result<(), String> {
    validate_name(&args.name)?;
    let cwd = env::current_dir().map_err(|e| format!("cannot get current directory: {e}"))?;
    let dir = cwd.join(&args.name);
    if dir.exists() {
        return Err(format!("destination `{}` already exists", dir.display()));
    }
    if let Err(e) = generate(&dir, &args.name) {
        let _ = fs::remove_dir_all(&dir);
        return Err(format!("cannot create project: {e}"));
    }
    println!("Created workspace `{}` at {}", args.name, dir.display());
    println!();
    println!("Next steps:");
    println!("  cd {}", args.name);
    println!("  cargo nxrs build");
    Ok(())
}
