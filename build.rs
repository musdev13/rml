//! Windows gives the main thread 1 MiB of stack, which the commands of a debug build
//! do not fit in; Linux gives it 8 MiB. The window needs the main thread, so another
//! one with more is no way out.

use std::env::var;
use std::process::Command;

const STACK: u32 = 8 * 1024 * 1024;
const RESOURCE: &str = "assets/windows/rml.rc";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let gnu = var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");
    // The icon in Explorer and of the shortcuts
    if gnu && cfg!(windows) {
        compile_with_windres();
    } else {
        embed_resource::compile_for(RESOURCE, ["rml"], embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
    if gnu {
        println!("cargo:rustc-link-arg-bins=-Wl,--stack,{STACK}");
    } else {
        println!("cargo:rustc-link-arg-bins=/STACK:{STACK}");
    }
}

/// `embed-resource` picks its compiler by the host: on Windows with the MSVC toolchain
/// it runs `rc.exe` also for a GNU target, whose linker cannot read the result.
fn compile_with_windres() {
    println!("cargo:rerun-if-changed=assets/windows");
    let object = format!("{}/rml-resource.o", var("OUT_DIR").unwrap());
    let format = match var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86") => "pe-i386",
        _ => "pe-x86-64",
    };
    let status = Command::new("windres")
        .args(["--target", format, "--output-format", "coff"])
        .args(["--include-dir", "assets/windows", RESOURCE, &object])
        .status()
        .expect("could not run windres of MinGW-w64, is it in PATH?");
    assert!(status.success(), "windres failed: {status}");
    println!("cargo:rustc-link-arg-bin=rml={object}");
}
