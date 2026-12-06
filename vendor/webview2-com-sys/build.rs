use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let out_dir = env::var("OUT_DIR").unwrap();
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "x86_64" | "arm64ec" => "x64",
        "x86" => "x86",
        "aarch64" => "arm64",
        other => panic!("unsupported target arch {}", other),
    };

    let src = PathBuf::from(manifest_dir).join(arch);
    let dst = PathBuf::from(out_dir).join(arch);
    std::fs::create_dir_all(&dst).unwrap();

    for lib in [
        "WebView2Loader.dll",
        "WebView2Loader.dll.lib",
        "WebView2LoaderStatic.lib",
    ] {
        let from = src.join(lib);
        if from.exists() {
            std::fs::copy(&from, dst.join(lib)).unwrap();
        }
    }

    // GNU rustc only resolves static libs as lib<name>.a, so expose the
    // MSVC-style WebView2LoaderStatic.lib under the MinGW name too.
    let static_lib = src.join("WebView2LoaderStatic.lib");
    if static_lib.exists() {
        std::fs::copy(&static_lib, dst.join("libWebView2LoaderStatic.a")).unwrap();
    }

    println!("cargo:rustc-link-search=native={}", dst.display());
    println!("cargo:rustc-link-lib=advapi32");
    println!("cargo:rerun-if-changed=build.rs");
}
