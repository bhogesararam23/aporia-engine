// Assemble the hand-written kernel with NASM and link it as a static library. x86-64 Linux only; on any
// other target the experiment still builds (without the assembly variant) and says so when it runs.
use std::process::Command;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(no_asm)");
    println!("cargo:rerun-if-changed=asm/kernel.asm");
    let target = std::env::var("TARGET").unwrap_or_default();
    if !(target.starts_with("x86_64") && target.contains("linux")) {
        println!("cargo:rustc-cfg=no_asm");
        return;
    }
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    let object = format!("{out}/kernel.o");
    let status = Command::new("nasm")
        .args(["-f", "elf64", "asm/kernel.asm", "-o", &object])
        .status();
    if !matches!(status, Ok(s) if s.success()) {
        println!("cargo:warning=nasm is missing or failed; the assembly variant is skipped");
        println!("cargo:rustc-cfg=no_asm");
        return;
    }
    let archive = format!("{out}/libkernel.a");
    let archived = Command::new("ar").args(["rcs", &archive, &object]).status();
    if !matches!(archived, Ok(s) if s.success()) {
        println!("cargo:rustc-cfg=no_asm");
        return;
    }
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-lib=static=kernel");
}
