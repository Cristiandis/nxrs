fn main() {
    println!("cargo:rerun-if-env-changed=NVK_SDK");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_FEATURE_VULKAN").is_none() {
        return;
    }
    match std::env::var_os("NVK_SDK") {
        Some(sdk) => {
            let lib = std::path::Path::new(&sdk).join("lib");
            println!("cargo:rustc-link-search=native={}", lib.display());
            // Do not bundle the archive into the rlib: it must link in the
            // same order as a C application against libnx.
            println!("cargo:rustc-link-lib=static:-bundle=vulkan_nouveau");
        }
        None => println!(
            "cargo:warning=the `vulkan` feature needs NVK_SDK set to the switch-mesa stage directory (set NVK_SDK=/path/to/stage-vk)"
        ),
    }
}
