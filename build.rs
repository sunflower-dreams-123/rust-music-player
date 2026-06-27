use std::path::Path;

fn main() {
    println!("cargo:rustc-link-search=native=lib");
    println!("cargo:rustc-link-lib=mpv");
    let dll_src = Path::new("lib/libmpv-2.dll");
    let dll_dst = Path::new("target/debug/libmpv-2.dll");
    if dll_src.exists() {
        std::fs::copy(dll_src, dll_dst).unwrap();
    }
}
