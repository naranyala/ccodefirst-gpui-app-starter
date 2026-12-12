# CForge — C-first GPUI desktop app starter

CForge is a Rust desktop application starter built with [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), designed to put native C development first. It combines a GPUI workbench shell with a small C library compiled at build time and called from Rust through the C ABI.

> **Project status:** early starter. The workbench can discover and display real C/C++ source and header files, but its tabs are read-only. The Build control, symbols panel, and build output are still illustrative. See [`TODOS.md`](TODOS.md) for the implementation roadmap.

## What works today

- GPUI desktop window with a C-oriented workbench layout.
- Welcome screen with a searchable, ranked list of C/C++ source and header files.
- Recursive C/C++ source and header discovery, with generated directories excluded.
- Fuzzy search matches characters in order, ignores case, and ranks closer/prefix matches higher.
- Selectable read-only tabs that load source from the active project; click the CForge header to return to Welcome.
- Optional project-directory argument; project-open and file-read errors are shown in the workbench.
- Native C header and implementation under `native/`.
- `build.rs` compiles the C source into a static library using the [`cc`](https://crates.io/crates/cc) crate.
- Rust calls `cforge_add` across an `extern "C"` boundary.
- Public Rust utility modules for fuzzy matching, project files, subprocess output, compiler diagnostics, settings, and reusable GPUI styling.
- `cargo test` covers utility behavior and the linked native function.

The process runner, diagnostics parser, settings store, and UI helpers are available as standalone building blocks; real project builds and editor settings are not wired into the visible workbench yet.

## Requirements

- Rust toolchain with Edition 2024 support.
- A working C compiler, such as Clang or GCC.
- The platform-specific graphics, windowing, and development libraries required by GPUI. Refer to the [GPUI project documentation](https://github.com/zed-industries/zed/tree/main/crates/gpui) for setup details.

## Build and run

```sh
cargo run
```

Open another project by passing its directory:

```sh
cargo run -- /path/to/c-project
```

The app scans the selected directory recursively for `.c`, `.h`, `.cc`, `.hh`, `.cpp`, and `.hpp` files. `.git`, `build`, `node_modules`, and `target` directories are excluded. The default project is the starter repository containing the app. On the Welcome screen, click the search field and type to filter; press Backspace to edit the query or Escape to clear it.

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
src/lib.rs            Public utility module exports
src/fuzzy.rs          Case-insensitive fuzzy matching and ranking
src/project.rs        C-source discovery and safe project file reads
src/process.rs        Polled child-process output and termination
src/diagnostics.rs    GCC/Clang diagnostic parsing
src/settings.rs       Versioned TOML settings and persistence
src/ui.rs             Reusable GPUI section headings and status badges
TODOS.md              Prioritized feature roadmap
```

The sample C API is declared in `native/include/core.h` and implemented in `native/src/core.c`. `build.rs` registers the C source and header for rebuilds and uses `cc` to compile the native static library. Rust declares the matching ABI in `src/main.rs` and calls it when the application starts.

## Extending the native C core

1. Add headers under `native/include/` and implementations under `native/src/`.
2. Register each implementation and its include directories in `build.rs`.
3. Keep C declarations and Rust `extern "C"` declarations in sync, using ABI-compatible types.
4. Add focused tests for C behavior and the Rust-to-C boundary.

The C library is compiled as part of the Rust build; the current UI does not yet edit files, invoke a separate project build, or let users choose compiler flags. Those capabilities are planned in [`TODOS.md`](TODOS.md).

## Design direction

Keep application UI, desktop integration, and orchestration in Rust; keep native behavior and the C-facing project surface in C. The roadmap prioritizes opening and editing real C projects, then real builds and diagnostics, followed by language tooling and debugging.
