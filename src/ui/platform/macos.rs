//! macOS 窗口标题栏与初始尺寸：保留原生左上角交通灯按钮，
//! 标题栏绘制应用图标、拖拽区域与主题切换。

use gpui::{App, Context, Div, MouseButton, Pixels, Size, Window, div, prelude::*, px, size, svg};

use crate::ui::{LOGO_SVG, MOON_SVG, Palette, RootView, SUN_SVG};

pub(in crate::ui) fn initial_window_size(cx: &App) -> Size<Pixels> {
    cx.primary_display()
        .map(|display| {
            let display_size = display.bounds().size;
            size(display_size.width * 0.6, display_size.height * 0.6)
        })
        .unwrap_or_else(|| size(px(1200.), px(760.)))
}

impl RootView {
    pub(in crate::ui) fn render_titlebar(
        &self,
        _window: &Window,
        p: Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme_icon = if self.dark {
            svg().data(MOON_SVG).size(px(16.)).text_color(p.fg)
        } else {
            svg().data(SUN_SVG).size(px(16.)).text_color(p.fg)
        };
        div()
            .h(px(40.))
            .flex_none()
            .flex()
            .items_center()
            .child(div().w(px(78.)).h(px(40.)).flex_none())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(36.))
                    .h(px(40.))
                    .child(svg().data(LOGO_SVG).size(px(20.)).text_color(p.fg)),
            )
            .child(div().flex_1().h(px(40.)).id("titlebar-drag").on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, _, window, _| {
                    window.start_window_move();
                }),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(46.))
                    .h(px(40.))
                    .cursor_pointer()
                    .id("theme-toggle")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dark = !this.dark;
                        cx.notify();
                    }))
                    .child(theme_icon),
            )
    }
}
