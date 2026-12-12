use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use gpui_platform::application;
use project::Project;
use std::path::{Path, PathBuf};

mod project;

struct Workbench {
    c_result: i32,
    project: Option<Project>,
    project_root: PathBuf,
    open_tabs: Vec<PathBuf>,
    active_file: Option<PathBuf>,
    source: String,
    project_error: Option<String>,
}

impl Workbench {
    fn new(project_root: PathBuf, c_result: i32) -> Self {
        let (project, project_error) = match Project::open(&project_root) {
            Ok(project) => (Some(project), None),
            Err(error) => (
                None,
                Some(format!(
                    "Could not open project at {}: {error}",
                    project_root.display()
                )),
            ),
        };
        let first_file = project
            .as_ref()
            .and_then(|project| project.source_files().first().cloned());
        let mut workbench = Self {
            c_result,
            project,
            project_root,
            open_tabs: Vec::new(),
            active_file: None,
            source: String::new(),
            project_error,
        };

        if let Some(first_file) = first_file {
            workbench.open_file(&first_file);
        }

        workbench
    }

    fn open_file(&mut self, relative_path: &Path) {
        let Some(project) = &self.project else {
            return;
        };

        if !self.open_tabs.iter().any(|path| path == relative_path) {
            self.open_tabs.push(relative_path.to_path_buf());
        }
        self.active_file = Some(relative_path.to_path_buf());

        match project.read_source(relative_path) {
            Ok(source) => {
                self.source = source;
                self.project_error = None;
            }
            Err(error) => {
                self.source.clear();
                self.project_error = Some(format!(
                    "Could not read {}: {error}",
                    relative_path.display()
                ));
            }
        }
    }
}

impl Render for Workbench {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let file_rows = match &self.project {
            Some(project) if project.source_files().is_empty() => vec![
                div()
                    .id("empty-project")
                    .pl(px(30.0))
                    .py(px(7.0))
                    .text_color(rgb(0x68758f))
                    .text_xs()
                    .child("No C source or header files found"),
            ],
            Some(project) => project
                .source_files()
                .iter()
                .map(|path| {
                    let path_for_click = path.clone();
                    let active = self.active_file.as_ref() == Some(path);
                    let color = if active { 0xc8d3f5 } else { 0x8993a7 };
                    let element_id = path.display().to_string();
                    div()
                        .id(element_id)
                        .ml(px(14.0))
                        .pl(px(16.0))
                        .py(px(7.0))
                        .bg(if active { rgb(0x202838) } else { rgb(0x131823) })
                        .text_color(rgb(color))
                        .text_sm()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_file(&path_for_click);
                            cx.notify();
                        }))
                        .child(path.display().to_string())
                })
                .collect(),
            None => vec![
                div()
                    .id("invalid-project")
                    .pl(px(30.0))
                    .py(px(7.0))
                    .text_color(rgb(0xff757f))
                    .text_xs()
                    .child(
                        self.project_error
                            .clone()
                            .unwrap_or_else(|| "Project unavailable".to_owned()),
                    ),
            ],
        };
        let tab_rows = self
            .open_tabs
            .iter()
            .map(|path| {
                let path_for_click = path.clone();
                let active = self.active_file.as_ref() == Some(path);
                let color = if active { 0xc8d3f5 } else { 0x68758f };
                let element_id = format!("tab-{}", path.display());
                div()
                    .id(element_id)
                    .h_full()
                    .flex()
                    .items_center()
                    .px(px(12.0))
                    .border_b_1()
                    .border_color(if active { rgb(0x9ece6a) } else { rgb(0x171d29) })
                    .text_color(rgb(color))
                    .text_xs()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_file(&path_for_click);
                        cx.notify();
                    }))
                    .child(
                        path.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string(),
                    )
            })
            .collect::<Vec<_>>();
        let code_rows = if let Some(error) = &self.project_error {
            vec![
                div()
                    .text_color(rgb(0xff757f))
                    .font_family("monospace")
                    .child(error.clone()),
            ]
        } else if self.source.is_empty() {
            vec![
                div()
                    .text_color(rgb(0x68758f))
                    .font_family("monospace")
                    .child("Select a C source or header file from the project."),
            ]
        } else {
            self.source
                .lines()
                .enumerate()
                .map(|(index, line)| {
                    let color = if line.trim_start().starts_with('#') {
                        0x7dcfff
                    } else if line.trim_start().starts_with("//") {
                        0x68758f
                    } else if line.contains("return") || line.contains("int32_t") {
                        0xc3a6ff
                    } else {
                        0xc8d3f5
                    };

                    div()
                        .flex()
                        .gap_4()
                        .w_full()
                        .py(px(2.0))
                        .child(
                            div()
                                .w(px(32.0))
                                .text_color(rgb(0x596275))
                                .child(format!("{:>2}", index + 1)),
                        )
                        .child(
                            div()
                                .font_family("monospace")
                                .text_color(rgb(color))
                                .child(line.to_owned()),
                        )
                })
                .collect()
        };
        let project_name = self
            .project_root
            .file_name()
            .unwrap_or(self.project_root.as_os_str())
            .to_string_lossy()
            .to_string();

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x10141d))
            .text_color(rgb(0xc8d3f5))
            .child(
                div()
                    .flex()
                    .h(px(48.0))
                    .items_center()
                    .justify_between()
                    .px(px(18.0))
                    .border_b_1()
                    .border_color(rgb(0x252c3a))
                    .bg(rgb(0x151a24))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .size(px(24.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded_sm()
                                    .bg(rgb(0x9ece6a))
                                    .text_color(rgb(0x10141d))
                                    .text_sm()
                                    .child("C"),
                            )
                            .child(div().text_color(rgb(0xc8d3f5)).text_sm().child("CForge"))
                            .child(
                                div()
                                    .text_color(rgb(0x68758f))
                                    .text_xs()
                                    .child("GPUI desktop starter"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .rounded_sm()
                                    .bg(rgb(0x202838))
                                    .px(px(10.0))
                                    .py(px(6.0))
                                    .text_color(rgb(0xa9b8d0))
                                    .text_xs()
                                    .child("C / native core"),
                            )
                            .child(
                                div()
                                    .rounded_sm()
                                    .bg(rgb(0x9ece6a))
                                    .px(px(12.0))
                                    .py(px(6.0))
                                    .text_color(rgb(0x10141d))
                                    .text_xs()
                                    .child("Build planned"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .w(px(228.0))
                            .border_r_1()
                            .border_color(rgb(0x252c3a))
                            .bg(rgb(0x131823))
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(16.0))
                                    .text_color(rgb(0x68758f))
                                    .text_xs()
                                    .child("C WORKSPACE"),
                            )
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(6.0))
                                    .text_color(rgb(0xc8d3f5))
                                    .text_sm()
                                    .child(format!("▾  {project_name}")),
                            )
                            .children(file_rows)
                            .child(
                                div()
                                    .mt(px(18.0))
                                    .px(px(16.0))
                                    .py(px(12.0))
                                    .border_t_1()
                                    .border_color(rgb(0x252c3a))
                                    .text_color(rgb(0x68758f))
                                    .text_xs()
                                    .child("NATIVE TOOLCHAIN"),
                            )
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(5.0))
                                    .text_color(rgb(0x8993a7))
                                    .text_xs()
                                    .child("Compiler     cc"),
                            )
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(5.0))
                                    .text_color(rgb(0x8993a7))
                                    .text_xs()
                                    .child("Linker       Rust"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .h(px(40.0))
                                    .items_center()
                                    .gap_3()
                                    .px(px(18.0))
                                    .border_b_1()
                                    .border_color(rgb(0x252c3a))
                                    .bg(rgb(0x171d29))
                                    .children(tab_rows),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_h_0()
                                    .p(px(18.0))
                                    .bg(rgb(0x10141d))
                                    .children(code_rows),
                            )
                            .child(
                                div()
                                    .flex()
                                    .h(px(172.0))
                                    .flex_col()
                                    .border_t_1()
                                    .border_color(rgb(0x252c3a))
                                    .bg(rgb(0x131823))
                                    .child(
                                        div()
                                            .flex()
                                            .h(px(36.0))
                                            .items_center()
                                            .justify_between()
                                            .px(px(18.0))
                                            .border_b_1()
                                            .border_color(rgb(0x252c3a))
                                            .child(
                                                div()
                                                    .text_color(rgb(0xc8d3f5))
                                                    .text_xs()
                                                    .child("BUILD OUTPUT"),
                                            )
                                            .child(
                                                div()
                                                    .text_color(rgb(0x9ece6a))
                                                    .text_xs()
                                                    .child("●  C core linked"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_2()
                                            .p(px(14.0))
                                            .font_family("monospace")
                                            .text_xs()
                                            .child(
                                                div()
                                                    .text_color(rgb(0x8993a7))
                                                    .child("$ cargo run"),
                                            )
                                            .child(div().text_color(rgb(0x9ece6a)).child(format!(
                                                "   native C call: cforge_add(7, 5) = {}",
                                                self.c_result
                                            )))
                                            .child(
                                                div()
                                                    .text_color(rgb(0x68758f))
                                                    .child("   GPUI workbench ready"),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .w(px(224.0))
                            .border_l_1()
                            .border_color(rgb(0x252c3a))
                            .bg(rgb(0x131823))
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(16.0))
                                    .text_color(rgb(0x68758f))
                                    .text_xs()
                                    .child("C SYMBOLS"),
                            )
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(8.0))
                                    .text_color(rgb(0xc3a6ff))
                                    .text_sm()
                                    .child("ƒ  cforge_add"),
                            )
                            .child(
                                div()
                                    .pl(px(38.0))
                                    .py(px(4.0))
                                    .text_color(rgb(0x68758f))
                                    .text_xs()
                                    .child("core.c : 3"),
                            )
                            .child(
                                div()
                                    .mt(px(20.0))
                                    .px(px(16.0))
                                    .py(px(12.0))
                                    .border_t_1()
                                    .border_color(rgb(0x252c3a))
                                    .text_color(rgb(0x68758f))
                                    .text_xs()
                                    .child("C / RUST BRIDGE"),
                            )
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(6.0))
                                    .text_color(rgb(0x8993a7))
                                    .text_xs()
                                    .child("Header     core.h"),
                            )
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(6.0))
                                    .text_color(rgb(0x8993a7))
                                    .text_xs()
                                    .child("Build      build.rs"),
                            )
                            .child(
                                div()
                                    .px(px(16.0))
                                    .py(px(6.0))
                                    .text_color(rgb(0x8993a7))
                                    .text_xs()
                                    .child("FFI        src/main.rs"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .h(px(26.0))
                    .items_center()
                    .justify_between()
                    .px(px(12.0))
                    .bg(rgb(0x9ece6a))
                    .text_color(rgb(0x10141d))
                    .text_xs()
                    .child(div().flex().gap_4().child("C core ready").child("Rust + C"))
                    .child(div().flex().gap_4().child("UTF-8").child("C source")),
            )
    }
}

unsafe extern "C" {
    fn cforge_add(left: i32, right: i32) -> i32;
}

fn main() {
    application().run(|cx: &mut App| {
        let c_result = unsafe { cforge_add(7, 5) };
        let project_root = std::env::args_os()
            .nth(1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
        let workbench = Workbench::new(project_root, c_result);
        let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| cx.new(|_| workbench),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::cforge_add;

    #[test]
    fn calls_native_c_core() {
        assert_eq!(unsafe { cforge_add(7, 5) }, 12);
    }
}
