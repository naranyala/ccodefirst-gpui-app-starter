# CForge — C-first GPUI app starter

A Rust desktop app shell built with [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), designed around a native C workspace. The starter includes a C-focused workbench layout, a small C library compiled by `cc`, and a Rust FFI call that verifies the native code is linked into the app.

## Run

```sh
cargo run
```

You need a Rust toolchain and a working C compiler (`cc`, Clang, or GCC). GPUI also requires the platform's usual windowing and graphics development libraries.

## C-first structure

```text
build.rs              Compiles the native C library
native/include/       Public C headers
native/src/           C implementation
src/main.rs           Rust GPUI app and C FFI boundary
```

`native/src/core.c` is compiled into a static library at build time. The app calls `cforge_add` through the C ABI, and displays the result in the build output panel. Replace this sample with the C modules your application needs; keep Rust focused on the desktop shell, orchestration, and explicit FFI boundaries.

## Next steps

- Add C translation units and headers under `native/`; register each source in `build.rs`.
- Replace the sample workbench panels with your project browser, editor, diagnostics, and native build controls.
- Add a test target for C behavior and Rust-to-C integration.
