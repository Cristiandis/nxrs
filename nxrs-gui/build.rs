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
            // same order as a C application against libnx. Some stage
            // directories have a real libvulkan_nouveau.a, others only the
            // full libvulkan.a.
            let archive = lib.join("libvulkan_nouveau.a");
            let real = std::fs::metadata(&archive)
                .map(|m| m.len() > 64)
                .unwrap_or(false);
            let name = if real { "vulkan_nouveau" } else { "vulkan" };
            println!("cargo:rustc-link-lib=static:-bundle={}", name);
            if name == "vulkan" {
                println!("cargo:rustc-link-lib=static:-bundle=zstd");
                println!("cargo:rustc-link-lib=static:-bundle=expat");
                println!("cargo:rustc-link-lib=static:-bundle=z");
            }
        }
        None => println!(
            "cargo:warning=the `vulkan` feature needs NVK_SDK set to the switch-mesa stage directory (set NVK_SDK=/path/to/stage-vk)"
        ),
    }
}
