use gpui::{Div, SharedString, div, prelude::*, px, rgb};

pub fn section_heading(text: impl Into<SharedString>) -> Div {
    div()
        .px(px(16.0))
        .py(px(12.0))
        .text_color(rgb(0x68758f))
        .text_xs()
        .child(text.into())
}

pub fn status_badge(text: impl Into<SharedString>, foreground: u32, background: u32) -> Div {
    div()
        .rounded_sm()
        .bg(rgb(background))
        .px(px(10.0))
        .py(px(6.0))
        .text_color(rgb(foreground))
        .text_xs()
        .child(text.into())
}
