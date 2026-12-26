//! Builds the kernel programs with the nightly toolchain and leaves the object
//! in OUT_DIR. Building loads nothing.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let ebpf = PathBuf::from("../traflet-ebpf");
    for path in ["../traflet-ebpf/src", "../traflet-ebpf/Cargo.toml", "../traflet-common/src"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let target_dir = out.join("ebpf-target");
    // Releases pin one nightly, so that a build can be repeated.
    println!("cargo:rerun-if-env-changed=TRAFLET_NIGHTLY");
    let nightly = env::var("TRAFLET_NIGHTLY").unwrap_or_else(|_| "nightly".into());
    let status = Command::new("rustup")
        .args(["run", &nightly, "cargo", "build", "--release"])
        .args(["--target", "bpfel-unknown-none", "-Z", "build-std=core"])
        .args(["--config", r#"target.bpfel-unknown-none.rustflags=["-C","debuginfo=2","-C","link-arg=--btf"]"#])
        .arg("--target-dir")
        .arg(&target_dir)
        .current_dir(&ebpf)
        // The outer build's compiler settings must not leak into this one.
        .env_remove("RUSTC")
        .env_remove("RUSTC_WRAPPER")
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .status()
        .expect("could not run rustup");
    assert!(status.success(), "building the kernel programs failed");
    std::fs::copy(target_dir.join("bpfel-unknown-none/release/traflet-ebpf"), out.join("traflet-ebpf"))
        .expect("copy the kernel object");
}
