fn main() {
    cc::Build::new()
        .file("native/src/core.c")
        .include("native/include")
        .compile("cforge_core");

    println!("cargo:rerun-if-changed=native/src/core.c");
    println!("cargo:rerun-if-changed=native/include/core.h");
}
