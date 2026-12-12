# CForge — C-first GPUI desktop app starter

CForge is a Rust desktop application starter built with [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), designed to put native C development first. It combines a GPUI desktop shell, a compiled C library, and explicit Rust/C FFI with reusable Rust utilities for project files, search, processes, diagnostics, settings, and UI styling.

> **Project status:** early starter. The Welcome screen discovers C/C++ files and provides fuzzy search; selected files open in read-only tabs. The Build control, symbols panel, and build output are illustrative, not connected to project build tools. Utility modules are implemented and tested, but subprocesses, diagnostics, and settings are not yet wired into those panels. See [`TODOS.md`](TODOS.md) for the roadmap.

## What is included

- GPUI desktop window with a C-oriented workbench and Welcome view.
- Recursive discovery and fuzzy-ranked search for C/C++ source and header files.
- Read-only source tabs loaded from the active project.
- Native C library compiled by `build.rs` and called from Rust.
- Public, independently testable Rust utility modules.

## Requirements

- Rust toolchain with Edition 2024 support.
- A working C compiler (`cc`, Clang, or GCC).
- Platform-specific graphics, windowing, and development libraries required by GPUI. See the [GPUI project documentation](https://github.com/zed-industries/zed/tree/main/crates/gpui) for platform setup.

## Build and run

Run CForge on its bundled sample project:

```sh
cargo run
```

Open a different C/C++ project by passing its directory:

```sh
cargo run -- /path/to/c-project
```

The app recursively searches for `.c`, `.h`, `.cc`, `.hh`, `.cpp`, and `.hpp` files. It skips `.git`, `build`, `node_modules`, and `target` directories. Without an argument, it opens the starter repository. On the Welcome screen, click the search field and type; matching is case-insensitive, matches characters in order, and ranks prefix and consecutive matches higher. Backspace edits the query, Escape clears it, and clicking a result opens its source.

## Verify the project

Run tests, compile the app, check formatting, and run Clippy:

```sh
cargo test
cargo check
cargo fmt --check
cargo clippy --all-targets
```

## Project layout

```text
build.rs              Compiles the native C library
native/include/       Public C headers
native/src/           C implementation
src/main.rs           GPUI app, workbench, and Rust FFI call
src/lib.rs            Public utility module exports
src/fuzzy.rs          Case-insensitive fuzzy matching and ranking
src/project.rs        C-source discovery and safe project file reads
src/process.rs        Polled child-process output and termination
src/diagnostics.rs    GCC/Clang diagnostic parsing
src/settings.rs       Versioned TOML settings and persistence
src/ui.rs             Reusable GPUI section headings and status badges
TODOS.md              Prioritized feature roadmap
```

## Rust and C integration

The public C API lives in `native/include/core.h`:

```c
#ifndef CFORGE_CORE_H
#define CFORGE_CORE_H

#include <stdint.h>

int32_t cforge_add(int32_t left, int32_t right);

#endif
```

Its implementation is in `native/src/core.c`:

```c
#include "core.h"

int32_t cforge_add(int32_t left, int32_t right) {
    return left + right;
}
```

`build.rs` compiles the C source into a static library using the [`cc`](https://crates.io/crates/cc) crate:

```rust
fn main() {
    cc::Build::new()
        .file("native/src/core.c")
        .include("native/include")
        .compile("cforge_core");

    println!("cargo:rerun-if-changed=native/src/core.c");
    println!("cargo:rerun-if-changed=native/include/core.h");
}
```

Rust declares the matching C ABI and calls it from the application:

```rust
unsafe extern "C" {
    fn cforge_add(left: i32, right: i32) -> i32;
}

fn add_in_c(left: i32, right: i32) -> i32 {
    unsafe { cforge_add(left, right) }
}

#[test]
fn c_ffi_returns_the_native_result() {
    assert_eq!(add_in_c(7, 5), 12);
}
```

When adding C functions, keep the header declaration, implementation, and Rust FFI types in sync. Prefer fixed-width C types such as `int32_t` at the boundary, and keep unsafe calls as narrow as possible.

## Utility modules

The modules below are exported from the `ccodefirst_gpui_app_starter` library crate. They are standalone building blocks; only project discovery and fuzzy search currently drive the visible Welcome/editor flow.

### Project discovery and source reads

`Project::open` canonicalizes a project root, recursively finds supported C/C++ files, and returns relative paths. `read_source` only reads a file discovered as part of that project.

```rust
use ccodefirst_gpui_app_starter::project::Project;
use std::io;

fn list_sources() -> io::Result<()> {
    let project = Project::open("/path/to/c-project")?;
    for source_path in project.source_files() {
        let source = project.read_source(source_path)?;
        println!("{}: {} bytes", source_path.display(), source.len());
    }

    Ok(())
}
```

### Fuzzy matching

`fuzzy::score` returns a ranking score for ordered, case-insensitive character matches, or `None` when the query does not match.

```rust
use ccodefirst_gpui_app_starter::fuzzy::score;

#[test]
fn ranks_c_source_matches() {
    assert!(score("nsc", "native/src/core.c").is_some());
    assert!(score("core", "core.c") > score("core", "native/src/core.c"));
    assert!(score("xyz", "native/src/core.c").is_none());
}
```

### Running external tools

`process::RunningProcess` captures stdout/stderr without waiting for the child to finish. Poll it from a background task or timer—not from GPUI's render function. Call `terminate` to stop a running child.

```rust
use ccodefirst_gpui_app_starter::process::{CommandSpec, RunningProcess};
use std::{io, path::Path, time::Duration};

fn check_c_source(project_root: &Path) -> io::Result<()> {
    let mut process = RunningProcess::spawn(
        CommandSpec::new("cc")
            .args(["-fsyntax-only", "native/src/core.c"])
            .current_dir(project_root),
    )?;

    loop {
        let snapshot = process.poll()?;
        for chunk in snapshot.new_output {
            eprint!("{}", chunk.text);
        }

        if snapshot.finished {
            if snapshot.success != Some(true) {
                return Err(io::Error::other(snapshot.stderr));
            }
            break;
        }

        std::thread::sleep(Duration::from_millis(16));
    }

    Ok(())
}
```

The example polls on the current thread for clarity. In the app, run the poll loop away from the render path and forward output chunks to UI state.

### Compiler diagnostics

`diagnostics::parse_gcc_clang_line` parses file, line, optional column, severity, and message from a GCC/Clang diagnostic line. Non-diagnostic lines return `None`.

```rust
use ccodefirst_gpui_app_starter::diagnostics::parse_gcc_clang_line;

fn report_diagnostic() {
    let line = "src/core.c:12:4: warning: unused value [-Wunused-value]";
    if let Some(diagnostic) = parse_gcc_clang_line(line) {
        println!(
            "{:?}:{}:{}: {}",
            diagnostic.severity,
            diagnostic.file.display(),
            diagnostic.line,
            diagnostic.message
        );
    }
}
```

### App settings

`SettingsStore` reads and writes a validated TOML file at a path chosen by the application. Missing files load defaults; malformed or unsupported settings return an error.

```rust
use ccodefirst_gpui_app_starter::settings::SettingsStore;
use std::io;

fn update_settings() -> io::Result<()> {
    let store = SettingsStore::new("/path/to/cforge/settings.toml");
    let mut settings = store.load()?;
    settings.remember_project("/path/to/c-project", 10);
    settings.editor.tab_width = 4;
    store.save(&settings)
}
```

### Reusable GPUI styling

`ui` provides small styled elements that can be composed into larger views:

```rust
use ccodefirst_gpui_app_starter::ui;

fn render_status() -> (gpui::Div, gpui::Div) {
    let heading = ui::section_heading("C SYMBOLS");
    let status = ui::status_badge("C core ready", 0x10141d, 0x9ece6a);
    (heading, status)
}
```

## Extending the native C core

1. Add headers under `native/include/` and implementations under `native/src/`.
2. Register each implementation and its include directories in `build.rs`.
3. Keep C declarations and Rust `extern "C"` declarations ABI-compatible.
4. Add focused tests for C behavior and the Rust-to-C boundary.

The sample C library is compiled as part of the Rust build. The visible workbench does not yet edit files, invoke a separate project build, select compiler flags, or surface parsed diagnostics; those features are tracked in [`TODOS.md`](TODOS.md).

## Design direction

Keep desktop UI, project orchestration, and tool integration in Rust; keep native behavior and the C-facing project surface in C. Add shared utilities when they serve multiple real app workflows, and keep the C toolchain visible and configurable as the editor grows.
