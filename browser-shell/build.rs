use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=fastink.ico");
    println!("cargo:rerun-if-changed=fastink.rc");
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    if out.is_empty() {
        return;
    }
    let obj = format!("{}/fastink_icon.o", out.replace('\\', "/"));
    let ok = Command::new("windres")
        .args(["fastink.rc", "-O", "coff", "-o", &obj])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok {
        println!("cargo:rustc-link-arg-bins={}", obj);
    }
}
