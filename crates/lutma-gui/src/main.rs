use gpui::{
    App, Bounds, QuitMode, TaskExt, Window, WindowAppearance, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};

use gpui_platform::application;

#[derive(Default)]
pub struct Counter {
    count: usize,
    dark_override: Option<bool>,
}

impl Render for Counter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self.dark_override.unwrap_or(matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));

        let (background, button, text) = if dark {
            (0x171717, 0xe5e5e5, 0x171717)
        } else {
            (0xf5f5f5, 0x171717, 0xffffff)
        };

        let foreground = if dark { 0xffffff } else { 0x171717 };

        div()
            .size_full()
            .bg(rgb(background))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .child(div().text_3xl().text_color(rgb(foreground)).child("Lutma"))
            .child(
                div()
                    .text_xl()
                    .text_color(rgb(foreground))
                    .child(format!("Counter: {}", self.count)),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        div()
                            .id("decrement")
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(button))
                            .text_color(rgb(text))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.count = this.count.saturating_sub(1);
                                cx.notify();
                            }))
                            .child("-"),
                    )
                    .child(
                        div()
                            .id("increment")
                            .px_4()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(button))
                            .text_color(rgb(text))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.count += 1;
                                cx.notify();
                            }))
                            .child("+"),
                    ),
            )
            .child(
                div()
                    .id("toggle-theme")
                    .px_4()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(button))
                    .text_color(rgb(text))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dark_override = Some(!dark);
                        cx.notify();
                    }))
                    .child("Toggle theme"),
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(800.0), px(600.0)), cx);

            cx.open_window(
                WindowOptions {
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("Lutma".into()),
                        appears_transparent: false,
                        traffic_light_position: None,
                    }),
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Counter::default()),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
