use std::process::Command;

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let rc = format!("{}\\app.rc", manifest_dir);
    let obj = format!("{}\\app_res.o", out_dir);
    let status = Command::new("windres")
        .args([&rc, "-O", "coff", "-o", &obj])
        .status()
        .expect("failed to run windres");
    assert!(status.success(), "windres failed");
    println!("cargo:rustc-link-arg-bins={}", obj);
    println!("cargo:rerun-if-changed={}", rc);
}
