# CForge roadmap

This roadmap describes the intended evolution from the current static workbench prototype into a practical C-first desktop development environment. Items are grouped by dependency and intended implementation order.

## 1. Make the workbench project-aware

- [ ] Add a project-open flow that selects a C project directory and reports filesystem errors.
- [ ] Replace the hard-coded explorer entries with a filesystem-backed tree, including expand/collapse and C/header-focused filtering.
- [ ] Replace `include_str!` source display with file-backed editor tabs.
- [ ] Support selecting, editing, creating, and saving C source and header files.
- [ ] Track dirty buffers and confirm before closing a tab or project with unsaved changes.
- [ ] Add C syntax highlighting and preserve whitespace, indentation, and line numbers.
- [ ] Add keyboard navigation and a command palette for common project and editor actions.

## 2. Add real native build workflows

- [ ] Define a project/build configuration model for compiler, target, include paths, defines, C standard, and build profiles.
- [ ] Support common C build inputs, starting with a documented simple project format and `compile_commands.json` import.
- [ ] Make the Build control launch a real build asynchronously without blocking the GPUI event loop.
- [ ] Stream actual compiler output to the output panel; show command, exit status, duration, and clear success/failure states.
- [ ] Parse compiler diagnostics and let users navigate from an error or warning to its file and line.
- [ ] Support cancellation and distinguish missing tools, configuration errors, and compiler failures.
- [ ] Add a separate test action for configured native test targets.

## 3. Integrate C language tools

- [ ] Integrate `clangd` using the active project's compilation configuration.
- [ ] Show diagnostics, completion, hover information, go-to-definition, references, and document symbols.
- [ ] Replace the sample symbols panel with symbols from the active C project.
- [ ] Detect unavailable language tools and provide actionable setup guidance.
- [ ] Add optional `clang-format` formatting and `clang-tidy` analysis actions.

## 4. Add native debugging

- [ ] Define launch configurations for the project's native executable and arguments.
- [ ] Integrate a debugger backend such as LLDB or GDB, with explicit availability checks.
- [ ] Add start, pause, continue, step, and stop controls.
- [ ] Display breakpoints, call stack, local variables, and debugger output.
- [ ] Map debugger stops to the active source file and line.

## 5. Harden the app for daily use

- [ ] Move the monolithic workbench rendering code into focused GPUI views and reusable components.
- [ ] Add persistent user preferences for workspace layout, editor settings, and recent projects.
- [ ] Add clear loading, empty, error, and recovery states for project, build, and tool operations.
- [ ] Add keyboard accessibility, focus behavior, and scalable layouts for different window sizes.
- [ ] Add automated tests for project discovery, file operations, build configuration, diagnostics parsing, and FFI behavior.
- [ ] Add CI checks for formatting, tests, and supported operating systems; document platform-specific GPUI and C compiler prerequisites.
- [ ] Add packaging and release instructions for supported desktop platforms.

## Completion criteria

- A user can open an existing C project, edit and save its source, run a configured build, and inspect real diagnostics without relying on hard-coded sample data.
- C language navigation and formatting operate on the active project, with missing external tools reported clearly.
- Native build and FFI behavior are covered by automated tests, and the app can be built using the documented platform prerequisites.
