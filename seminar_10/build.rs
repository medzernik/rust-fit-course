//! learn about build.rs: https://doc.rust-lang.org/cargo/reference/build-scripts.html

use std::{env, path::Path, process::Command};

fn main() {
    // "local C code"
    let out_dir = env::var("OUT_DIR").unwrap();

    println!("cargo::rustc-link-search={out_dir}");
    println!("cargo::rustc-link-lib=static=add");
    println!("cargo:rerun-if-changed=src/add.c");
    // cc::Build::new()
    //     //.cpp(true)
    //     .file("src/add.c")
    //     .compile("add");

    Command::new("gcc")
        .args(&["-c", "src/add.c", "-o"])
        .arg(&format!("{out_dir}/add.o"))
        .status()
        .unwrap();

    Command::new("ar")
        .args(&["rcs", "libadd.a", "add.o"])
        .current_dir(&Path::new(&out_dir))
        .status()
        .unwrap();

    // ----

    // "3rd party library"
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let snappy_path = Path::new(&manifest_dir).join("snappy");

    Command::new("cmake")
        .args(&[snappy_path])
        .current_dir(&Path::new(&out_dir))
        .status()
        .unwrap();

    Command::new("make").current_dir(&out_dir).status().unwrap();

    println!("cargo:rerun-if-changed=snappy");
    println!("cargo:rustc-link-search=snappy/build");
}
