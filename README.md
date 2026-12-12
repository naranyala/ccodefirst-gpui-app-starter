# CForge — C-first GPUI desktop app starter

CForge is a Rust desktop application starter built with [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), designed to put native C development first. It combines a GPUI workbench shell with a small C library compiled at build time and called from Rust through the C ABI.

> **Project status:** early starter. The current workbench is a static UI prototype, not yet a project-aware editor. Its explorer, tabs, Build control, symbols panel, and build output are illustrative; only the sample C compilation and Rust-to-C function call are real. See [`TODOS.md`](TODOS.md) for the implementation roadmap.

## What works today

- GPUI desktop window with a C-oriented workbench layout.
- Native C header and implementation under `native/`.
- `build.rs` compiles the C source into a static library using the [`cc`](https://crates.io/crates/cc) crate.
- Rust calls `cforge_add` across an `extern "C"` boundary.
- `cargo test` checks that the linked native function returns the expected result.

## Requirements

- Rust toolchain with Edition 2024 support.
- A working C compiler, such as Clang or GCC.
- The platform-specific graphics, windowing, and development libraries required by GPUI. Refer to the [GPUI project documentation](https://github.com/zed-industries/zed/tree/main/crates/gpui) for setup details.

## Build and run

```sh
cargo run
```

Run the integration test and formatting check:

```sh
cargo test
cargo fmt --check
```

## Project layout

```text
build.rs              Compiles the native C library
native/include/       Public C headers
native/src/           C implementation
src/main.rs           GPUI window, workbench UI, and Rust FFI call
TODOS.md              Prioritized feature roadmap
```

The sample C API is declared in `native/include/core.h` and implemented in `native/src/core.c`. `build.rs` registers the C source and header for rebuilds and uses `cc` to compile the native static library. Rust declares the matching ABI in `src/main.rs` and calls it when the application starts.

## Extending the native C core

1. Add headers under `native/include/` and implementations under `native/src/`.
2. Register each implementation and its include directories in `build.rs`.
3. Keep C declarations and Rust `extern "C"` declarations in sync, using ABI-compatible types.
4. Add focused tests for C behavior and the Rust-to-C boundary.

The C library is compiled as part of the Rust build; the current UI does not yet invoke a separate project build or let users choose compiler flags. Those capabilities are planned in [`TODOS.md`](TODOS.md).

## Design direction

Keep application UI, desktop integration, and orchestration in Rust; keep native behavior and the C-facing project surface in C. The roadmap prioritizes opening and editing real C projects, then real builds and diagnostics, followed by language tooling and debugging.
