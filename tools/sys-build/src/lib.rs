//! Shared build script helpers for the `nxrs-sys` and `deko3d-sys` crates.

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Paths inside a devkitPro installation, plus the C compiler choice.
pub struct DevkitPro {
    pub root: PathBuf,
    pub libnx_include: PathBuf,
    pub libnx_lib: PathBuf,
    pub newlib_include: PathBuf,
    pub newlib_lib: PathBuf,
    pub gcc_include: Option<PathBuf>,
}

impl DevkitPro {
    /// Reads `DEVKITPRO`, defaulting to `/opt/devkitpro`.
    pub fn from_env() -> Self {
        let root = env::var_os("DEVKITPRO")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/opt/devkitpro"));
        let newlib_root = root.join("devkitA64/aarch64-none-elf");
        let gcc = root.join("devkitA64/bin/aarch64-none-elf-gcc");
        let gcc_include = if gcc.exists() {
            std::process::Command::new(&gcc)
                .arg("-print-file-name=include")
                .output()
                .ok()
                .and_then(|o| String::from_utf8(o.stdout).ok())
                .map(|s| PathBuf::from(s.trim()))
                .filter(|p| p.exists())
        } else {
            None
        };
        Self {
            libnx_include: root.join("libnx/include"),
            libnx_lib: root.join("libnx/lib"),
            newlib_include: newlib_root.join("include"),
            newlib_lib: newlib_root.join("lib"),
            root,
            gcc_include,
        }
    }

    /// The compiler for bare-metal AArch64 code.
    pub fn c_compiler(&self) -> Command {
        let gcc = self.root.join("devkitA64/bin/aarch64-none-elf-gcc");
        if gcc.exists() {
            Command::new(gcc)
        } else {
            let mut cmd = Command::new("clang");
            cmd.arg("--target=aarch64-none-elf");
            cmd
        }
    }

    /// Emits the linker search paths and libraries common to both crates.
    pub fn emit_link_search(&self, out_dir: &Path) {
        println!("cargo:rustc-link-search=native={}", out_dir.display());
        println!("cargo:rustc-link-search=native={}", self.libnx_lib.display());
        println!("cargo:rustc-link-search=native={}", self.newlib_lib.display());
    }
}

/// Inputs for running bindgen.
pub struct BindgenConfig<'a> {
    pub header: &'a str,
    pub description: &'a str,
    pub devkitpro: &'a DevkitPro,
    pub manifest_dir: &'a Path,
    pub out_dir: &'a Path,
}

/// Generates bindings for one C header.
pub fn generate_bindings(cfg: &BindgenConfig) -> bindgen::Bindings {
    let mut clang_args: Vec<String> = vec![
        "--target=aarch64-none-elf".to_string(),
        format!("-I{}", cfg.devkitpro.libnx_include.display()),
        format!("-isystem{}", cfg.devkitpro.newlib_include.display()),
    ];
    clang_args.push(format!("-I{}", cfg.manifest_dir.display()));
    clang_args.push(format!("-I{}", cfg.out_dir.display()));
    clang_args.push("-D__SWITCH__".to_string());

    bindgen::Builder::default()
        .header(cfg.header)
        .clang_args(clang_args)
        .use_core()
        .ctypes_prefix("core::ffi")
        .generate_inline_functions(false)
        .layout_tests(false)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .unwrap_or_else(|_| panic!("bindgen failed to generate {} bindings", cfg.description))
}

/// The generated wrapper files from [`generate_inline_wrappers`].
pub struct GeneratedWrappers {
    pub header: PathBuf,
    pub source: PathBuf,
}

/// Inputs for generating C wrappers around static inline header functions.
pub struct InlineConfig<'a> {
    /// Human readable library name, such as `libnx` or `deko3d`.
    pub description: &'a str,
    /// File name prefix, such as `nxrs` or `deko3d`.
    pub tag: &'a str,
    /// Wrapper function prefix, such as `nxrs_inline_` or `deko3d_inline_`.
    pub prefix: &'a str,
    /// Text that marks header declarations from this library in aux-info output.
    pub marker: PathBuf,
    /// Include lines for the probe translation unit.
    pub probe_includes: &'a str,
    /// Include lines for the generated wrapper source.
    pub source_includes: &'a str,
    pub devkitpro: &'a DevkitPro,
    pub manifest_dir: &'a Path,
    pub out_dir: &'a Path,
}

struct InlineFn {
    return_type: String,
    name: String,
    params: Vec<(String, String)>,
}

/// Scans the headers for static inline helpers and writes C wrappers so
/// bindgen and Rust callers can link them.
///
/// The C compiler lists every declared function with `-aux-info`. A `static`
/// declaration from a library header is a static inline helper.
pub fn generate_inline_wrappers(cfg: &InlineConfig) -> GeneratedWrappers {
    let probe = cfg.out_dir.join(format!("{}_inline_probe.c", cfg.tag));
    fs::write(&probe, cfg.probe_includes).expect("failed to write inline probe source");

    let aux = cfg.out_dir.join(format!("{}_inline_probe.aux", cfg.tag));
    let _ = fs::remove_file(&aux);
    let obj = cfg.out_dir.join(format!("{}_inline_probe.o", cfg.tag));

    let mut cc = cfg.devkitpro.c_compiler();
    cc.arg("-ffreestanding")
        .arg("-march=armv8-a+crc+crypto")
        .arg("-mtune=cortex-a57")
        .arg("-I")
        .arg(&cfg.devkitpro.libnx_include)
        .arg("-isystem")
        .arg(&cfg.devkitpro.newlib_include)
        .arg("-I")
        .arg(cfg.manifest_dir)
        .arg("-D__SWITCH__")
        .arg("-aux-info")
        .arg(&aux)
        .arg("-c")
        .arg(&probe)
        .arg("-o")
        .arg(&obj);
    run(&mut cc, &format!("C compiler for {} inline wrapper scan", cfg.description));

    let aux_text = fs::read_to_string(&aux).expect("failed to read compiler aux-info output");
    let marker = cfg.marker.display().to_string();

    let mut fns: Vec<InlineFn> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for line in aux_text.lines() {
        if !line.contains(&marker) {
            continue;
        }
        let Some(decl_start) = line.find("static ") else {
            continue;
        };
        let rest = &line[decl_start + "static ".len()..];
        let Some(semi) = rest.find(';') else {
            continue;
        };
        let decl = rest[..semi].trim();
        let Some(lp) = decl.rfind('(') else {
            continue;
        };
        let Some(rp) = decl.rfind(')') else {
            continue;
        };
        if rp < lp {
            continue;
        }
        let left = decl[..lp].trim();
        let param_text = decl[lp + 1..rp].trim();

        // The function name is the last identifier before the parameter list.
        let name_start = left
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .map(|i| i + 1)
            .unwrap_or(0);
        let name = left[name_start..].trim();
        let return_type = left[..name_start].trim();
        if name.is_empty() || return_type.is_empty() {
            continue;
        }
        if !seen.insert(name.to_string()) {
            continue;
        }

        let mut params = Vec::new();
        if !param_text.is_empty() && param_text != "void" {
            let mut ok = true;
            for (i, raw) in split_top_level(param_text).into_iter().enumerate() {
                let raw = raw.trim();
                if raw.is_empty() {
                    ok = false;
                    break;
                }
                // The parameter name is the last identifier; type names such
                // as `u64` in `u64 x` stay in the type.
                let end = raw
                    .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .map(|i| i + 1);
                let (ty, pname) = match end {
                    Some(start)
                        if start < raw.len()
                            && !raw[start..].chars().next().unwrap().is_ascii_digit() =>
                    {
                        let pname = &raw[start..];
                        let ty = raw[..start].trim();
                        if ty.is_empty() {
                            (raw.to_string(), format!("p{i}"))
                        } else {
                            (ty.to_string(), pname.to_string())
                        }
                    }
                    _ => (raw.to_string(), format!("p{i}")),
                };
                if ty.contains("(*") || ty.contains("...") {
                    // Function pointer and variadic parameters need special
                    // handling. None exist in libnx 4.12.0 or deko3d 0.5.0.
                    ok = false;
                    break;
                }
                params.push((ty, pname));
            }
            if !ok {
                seen.remove(name);
                continue;
            }
        }

        fns.push(InlineFn {
            return_type: return_type.to_string(),
            name: name.to_string(),
            params,
        });
    }

    if fns.is_empty() {
        panic!(
            "no {} static inline functions found while scanning headers",
            cfg.description
        );
    }

    let mut header = format!(
        "#pragma once\n\n/* Generated by build.rs from the {} headers. Do not edit. */\n\n",
        cfg.description
    );
    let mut source = format!(
        "/* Generated by build.rs from the {} headers. Do not edit. */\n{}",
        cfg.description, cfg.source_includes
    );

    for f in &fns {
        let params_decl = if f.params.is_empty() {
            "void".to_string()
        } else {
            f.params
                .iter()
                .map(|(ty, name)| format!("{ty} {name}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let args = f
            .params
            .iter()
            .map(|(_, name)| name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let call = if args.is_empty() {
            format!("{}()", f.name)
        } else {
            format!("{}({})", f.name, args)
        };
        let wrapped = format!("{}{}", cfg.prefix, f.name);
        header.push_str(&format!(
            "/** Wrapper for the {} static inline function `{}`. */\n\
             {} {}({});\n\n",
            cfg.description, f.name, f.return_type, wrapped, params_decl,
        ));
        if f.return_type == "void" {
            source.push_str(&format!(
                "void {wrapped}({params_decl}) {{ {call}; }}\n"
            ));
        } else {
            source.push_str(&format!(
                "{} {wrapped}({params_decl}) {{ return {call}; }}\n",
                f.return_type
            ));
        }
    }

    let header_path = cfg.out_dir.join(format!("{}_generated_wrappers.h", cfg.tag));
    let source_path = cfg.out_dir.join(format!("{}_generated_wrappers.c", cfg.tag));
    fs::write(&header_path, header).expect("failed to write generated wrapper header");
    fs::write(&source_path, source).expect("failed to write generated wrapper source");
    GeneratedWrappers {
        header: header_path,
        source: source_path,
    }
}

fn split_top_level(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (i, c) in text.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

/// Inputs for compiling C wrapper sources into a static archive.
pub struct CompileConfig<'a> {
    pub archive_name: &'a str,
    pub sources: &'a [PathBuf],
    pub devkitpro: &'a DevkitPro,
    pub manifest_dir: &'a Path,
    pub out_dir: &'a Path,
}

/// Compiles `sources` and archives them into `out_dir/archive_name`.
pub fn compile_wrappers(cfg: &CompileConfig) {
    let mut objects = Vec::new();
    for source in cfg.sources {
        let file_name = source
            .file_name()
            .expect("wrapper source has a file name")
            .to_string_lossy();
        let object = cfg.out_dir.join(format!(
            "{}.o",
            source.file_stem().expect("wrapper source has a stem").to_string_lossy()
        ));
        let mut cc = cfg.devkitpro.c_compiler();
        cc.arg("-ffreestanding")
            .arg("-fPIE")
            .arg("-march=armv8-a+crc+crypto")
            .arg("-mtune=cortex-a57")
            .arg("-I")
            .arg(&cfg.devkitpro.libnx_include)
            .arg("-isystem")
            .arg(&cfg.devkitpro.newlib_include)
            .arg("-I")
            .arg(cfg.out_dir)
            .arg("-I")
            .arg(cfg.manifest_dir)
            .arg("-D__SWITCH__")
            .arg("-c")
            .arg(source)
            .arg("-o")
            .arg(&object);
        run(
            &mut cc,
            &format!("C compiler for {} wrappers ({file_name})", file_name),
        );
        objects.push(object);
    }

    let toolchain_bin = cfg.devkitpro.root.join("devkitA64/bin");
    let toolchain_ar = toolchain_bin.join("aarch64-none-elf-ar");
    let ar = if toolchain_ar.exists() {
        toolchain_ar
    } else if command_exists("llvm-ar") {
        PathBuf::from("llvm-ar")
    } else {
        PathBuf::from("ar")
    };

    let archive = cfg.out_dir.join(cfg.archive_name);
    let _ = fs::remove_file(&archive);
    let mut ar_cmd = Command::new(ar);
    ar_cmd.arg("crs").arg(&archive);
    for object in &objects {
        ar_cmd.arg(object);
    }
    run(&mut ar_cmd, "archiver for C wrappers");
}

fn run(cmd: &mut Command, what: &str) {
    let status = cmd
        .status()
        .unwrap_or_else(|err| panic!("failed to start {what}: {err}"));
    if !status.success() {
        panic!("{what} failed with status {status}");
    }
}

fn command_exists(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}
