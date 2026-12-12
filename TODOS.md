# CForge roadmap

This roadmap describes the intended evolution from the current C-first desktop prototype into a practical native development environment. Items are grouped by dependency and intended implementation order.

## 0. Shared utility modules

- [x] Export separate, testable Rust modules for fuzzy matching, project files, child processes, diagnostics, settings, and reusable GPUI styling.
- [x] Provide a poll-based subprocess runner that captures stdout/stderr and supports termination without blocking the UI thread.
- [x] Define a shared diagnostic type and parse GCC/Clang file, line, column, severity, and message fields.
- [x] Add validated TOML app settings with default values, recent-project ordering, and persistent load/save.
- [ ] Connect process output and parsed diagnostics to the workbench's build and problems panels.
- [ ] Connect settings persistence to project opening, editor preferences, and tool configuration.

## 1. Make the workbench project-aware

- [x] Accept an optional project directory as the first command-line argument; default to the starter project and show project-open errors in the workbench.
- [ ] Add an in-app directory picker and a recent-projects list.
- [x] Discover C/C++ source and header files recursively, skip common generated directories, and show project-relative paths.
- [x] Add a welcome/list demo with fuzzy-ranked file search; selecting a result opens it in the read-only editor.
- [x] Add case-insensitive, ordered-character fuzzy matching with ranking tests.
- [ ] Render discovered paths as an expandable directory tree with C/header-focused filtering.
- [x] Replace `include_str!` source display with file-backed, selectable read-only tabs.
- [ ] Close tabs, handle duplicate basenames clearly, and preserve the active tab when the file list changes.
- [ ] Support selecting, editing, creating, and saving C source and header files.
- [ ] Track dirty buffers and confirm before closing a tab or project with unsaved changes.
- [ ] Add C syntax highlighting and preserve whitespace, indentation, and line numbers.
- [ ] Add arrow-key result navigation, Enter-to-open, and a clear-query affordance to the welcome search.
- [ ] Replace the demo search field with a complete text input supporting caret movement, selection, and accessible labeling.
- [ ] Add keyboard navigation, focus handling, and a command palette for common project and editor actions.

## 2. Add real native build workflows

- [ ] Define a versioned project/build configuration model for compiler, target, include paths, defines, C standard, and named build profiles.
- [ ] Support common build inputs, starting with a documented native C target format and `compile_commands.json` import.
- [ ] Make the Build control launch a real build asynchronously without blocking the GPUI event loop.
- [ ] Stream actual compiler output to the output panel; display the command, elapsed time, exit status, and explicit success/failure states.
- [x] Parse GCC/Clang diagnostics into a shared file, line, column, severity, and message model.
- [ ] Display parsed diagnostics and navigate to the reported source location.
- [ ] Support build cancellation and distinguish missing tools, invalid configuration, spawn failures, and compiler failures.
- [ ] Add a separate test action for configured native test targets.

## 3. Integrate C language tools

- [ ] Manage the `clangd` process lifecycle per project and initialize it from the active compilation configuration.
- [ ] Implement the LSP transport and document synchronization needed for diagnostics, completion, hover, definition, references, and symbols.
- [ ] Replace the sample symbols panel with indexed symbols from the active C project.
- [ ] Show actionable states for an unavailable server, initialization failure, and stale compilation data.
- [ ] Detect unavailable language tools and provide actionable setup guidance.
- [ ] Add optional `clang-format` formatting and `clang-tidy` analysis actions, with project-level configuration.

## 4. Add native debugging

- [ ] Define validated launch configurations for the project's native executable, arguments, environment, and working directory.
- [ ] Choose and integrate a debugger protocol/backend such as LLDB DAP or GDB/MI, with explicit availability checks.
- [ ] Add start, pause, continue, step-over, step-into, step-out, and stop controls.
- [ ] Add source breakpoints and display call stack, local variables, watches, and debugger output.
- [ ] Map debugger stops to the active source file and line.

## 5. Harden the app for daily use

- [ ] Split project state, file navigation, editor tabs, build output, and symbol views into focused GPUI components.
- [ ] Add persistent user preferences for workspace layout, editor settings, tool paths, and recent projects.
- [ ] Add clear loading, empty, error, and recovery states for project, file, build, and language-tool operations.
- [ ] Add keyboard accessibility, focus behavior, and layouts that adapt to smaller windows.
- [x] Add unit tests for C-source discovery/filtering and the Rust-to-C FFI call.
- [x] Add unit tests for fuzzy matching, case folding, ordering, and match ranking.
- [x] Add unit tests for child-process output/status, diagnostic parsing, and settings persistence/validation.
- [ ] Add tests for file operations and build configuration.
- [ ] Add CI checks for formatting, tests, and supported operating systems; document platform-specific GPUI and C compiler prerequisites.
- [ ] Add packaging and release instructions for supported desktop platforms.

## Completion criteria

- A user can open an existing C project, edit and save its source, run a configured build, and inspect real diagnostics without relying on hard-coded sample data.
- C language navigation and formatting operate on the active project, with missing external tools reported clearly.
- Native build and FFI behavior are covered by automated tests, and the app can be built using the documented platform prerequisites.
