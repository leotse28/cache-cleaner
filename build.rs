//! Toolchain-aware build script.
//!
//! - GNU  toolchain: compile app.rc with MinGW's `windres` into a COFF object.
//! - MSVC toolchain: compile app.rc with the Windows SDK's `rc.exe` into a .res.
//!
//! Either way the result is fed to the linker as a binary link argument, which
//! embeds the app icon into the exe.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let out_dir = env::var("OUT_DIR").unwrap();
    let rc = format!("{}\\app.rc", manifest_dir);

    match env::var("CARGO_CFG_TARGET_ENV").unwrap().as_str() {
        "msvc" => link_msvc(&rc, &out_dir),
        _ => link_gnu(&rc, &out_dir),
    }

    println!("cargo:rerun-if-changed={}", rc);
    println!("cargo:rerun-if-changed=app.ico");

    // The statically linked WebView2Loader pulls in these Win32 imports.
    for lib in ["ole32", "shlwapi", "oleaut32", "advapi32", "user32", "gdi32", "shell32", "version"] {
        println!("cargo:rustc-link-lib={}", lib);
    }
}

/// MinGW: `windres app.rc -O coff -o app_res.o`
fn link_gnu(rc: &str, out_dir: &str) {
    let obj = format!("{}\\app_res.o", out_dir);
    let status = Command::new("windres")
        .args([rc, "-O", "coff", "-o", &obj])
        .status()
        .expect("failed to run windres (is MinGW on PATH?)");
    assert!(status.success(), "windres failed");
    println!("cargo:rustc-link-arg-bins={}", obj);
}

/// MSVC: `rc.exe /nologo /fo app_res.res app.rc`
fn link_msvc(rc: &str, out_dir: &str) {
    let res = format!("{}\\app_res.res", out_dir);
    let rc_exe = find_rc().expect("rc.exe not found; install the Windows 10/11 SDK");
    let status = Command::new(&rc_exe)
        .args(["/nologo", "/fo", &res, rc])
        .status()
        .unwrap_or_else(|e| panic!("failed to run {}: {}", rc_exe.display(), e));
    assert!(status.success(), "rc.exe failed");
    println!("cargo:rustc-link-arg-bins={}", res);
}

/// Locate the newest `rc.exe` under the Windows Kits bin directory.
fn find_rc() -> Option<PathBuf> {
    let roots = [
        r"C:\Program Files (x86)\Windows Kits\10\bin",
        r"C:\Program Files\Windows Kits\10\bin",
    ];
    let mut best: Option<(Vec<u8>, PathBuf)> = None;
    for root in roots {
        let Ok(dir) = std::fs::read_dir(root) else { continue };
        for entry in dir.flatten() {
            let candidate = entry.path().join("x64").join("rc.exe");
            if candidate.exists() {
                let key = entry.file_name().into_string().unwrap().into_bytes();
                if best.as_ref().map_or(true, |(v, _)| key > *v) {
                    best = Some((key, candidate));
                }
            }
        }
    }
    best.map(|(_, p)| p)
}