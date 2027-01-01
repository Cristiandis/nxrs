use nxrs_sys_build::{
    BindgenConfig, CompileConfig, DevkitPro, InlineConfig, compile_wrappers, generate_bindings,
    generate_inline_wrappers,
};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    for file in [
        "wrapper.h",
        "nxrs_extra_headers.h",
        "nxrs_wrappers.h",
        "wrappers.c",
        "std_support.c",
    ] {
        println!("cargo:rerun-if-changed={file}");
    }
    println!("cargo:rerun-if-env-changed=DEVKITPRO");
    println!("cargo:rerun-if-env-changed=DOCS_RS");
    println!("cargo:rerun-if-env-changed=NXRS_SAVE_PREGEN");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    let out_file = out_dir.join("bindings.rs");

    if env::var_os("DOCS_RS").is_some() {
        let pregen = Path::new("pregen/bindings.rs");
        if !pregen.exists() {
            panic!(
                "DOCS_RS is set but pregen/bindings.rs is missing. \
                 Regenerate it with NXRS_SAVE_PREGEN=1 before packaging."
            );
        }
        fs::copy(pregen, &out_file).expect("failed to copy pregenerated bindings");
        return;
    }

    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let devkitpro = DevkitPro::from_env();
    if !devkitpro.libnx_include.join("switch.h").exists() {
        panic!(
            "libnx headers not found at {}. Set DEVKITPRO to your devkitPro installation.",
            devkitpro.libnx_include.display()
        );
    }

    let wrappers = generate_inline_wrappers(&InlineConfig {
        description: "libnx",
        tag: "nxrs",
        prefix: "nxrs_inline_",
        marker: devkitpro.libnx_include.join("switch"),
        probe_includes: "#include \"nxrs_extra_headers.h\"\n#include \"nxrs_wrappers.h\"\n",
        source_includes: "#include \"nxrs_extra_headers.h\"\n\n",
        devkitpro: &devkitpro,
        manifest_dir: &manifest_dir,
        out_dir: &out_dir,
    });
    let sources = [
        manifest_dir.join("wrappers.c"),
        manifest_dir.join("std_support.c"),
        wrappers.source,
    ];
    compile_wrappers(&CompileConfig {
        archive_name: "libnxrs_wrappers.a",
        sources: &sources,
        devkitpro: &devkitpro,
        manifest_dir: &manifest_dir,
        out_dir: &out_dir,
    });

    let bindings = generate_bindings(&BindgenConfig {
        header: "wrapper.h",
        description: "libnx",
        devkitpro: &devkitpro,
        manifest_dir: &manifest_dir,
        out_dir: &out_dir,
    });
    bindings
        .write_to_file(&out_file)
        .expect("failed to write generated bindings");

    if env::var_os("NXRS_SAVE_PREGEN").is_some() {
        let pregen = Path::new("pregen/bindings.rs");
        fs::create_dir_all(pregen.parent().unwrap()).expect("failed to create pregen directory");
        fs::copy(&out_file, pregen).expect("failed to save pregenerated bindings");
    }

    devkitpro.emit_link_search(&out_dir);
    println!("cargo:rustc-link-lib=static=nxrs_wrappers");
    println!("cargo:rustc-link-lib=static=nx");
    println!("cargo:rustc-link-lib=static=sysbase");
    // `c` and `m` come from the Switch linker's start group, after libnx.
    // Bundling newlib's `c` here would pull its fcntl before libnx's socket
    // object, and programs that use both (for example with Vulkan) would get
    // a duplicate symbol error.
}
