use gpui::{
    App, Bounds, Context, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use gpui_platform::application;

const SOURCE: &str = include_str!("../native/src/core.c");

struct Workbench {
    c_result: i32,
}

impl Render for Workbench {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let code_rows = SOURCE.lines().enumerate().map(|(index, line)| {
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
        });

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
                                    .child("Build"),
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
                                    .child("▾  cforge"),
                            )
                            .child(
                                div()
                                    .pl(px(30.0))
                                    .py(px(7.0))
                                    .text_color(rgb(0x9ece6a))
                                    .text_sm()
                                    .child("▾  native"),
                            )
                            .child(
                                div()
                                    .ml(px(14.0))
                                    .pl(px(16.0))
                                    .py(px(8.0))
                                    .bg(rgb(0x202838))
                                    .text_color(rgb(0xc8d3f5))
                                    .text_sm()
                                    .child("●  core.c"),
                            )
                            .child(
                                div()
                                    .pl(px(46.0))
                                    .py(px(7.0))
                                    .text_color(rgb(0x8993a7))
                                    .text_sm()
                                    .child("core.h"),
                            )
                            .child(
                                div()
                                    .pl(px(30.0))
                                    .py(px(7.0))
                                    .text_color(rgb(0x8993a7))
                                    .text_sm()
                                    .child("▸  src"),
                            )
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
                                    .child(
                                        div()
                                            .h_full()
                                            .flex()
                                            .items_center()
                                            .px(px(12.0))
                                            .border_b_1()
                                            .border_color(rgb(0x9ece6a))
                                            .text_color(rgb(0xc8d3f5))
                                            .text_xs()
                                            .child("core.c"),
                                    )
                                    .child(
                                        div().text_color(rgb(0x68758f)).text_xs().child("core.h"),
                                    ),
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
        let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| cx.new(|_| Workbench { c_result }),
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
