use gpui::{Div, div, prelude::*, px};

use crate::{
    app::LutmaApp,
    components::dropdown::appearance_dropdown,
    theme::{Appearance, Palette},
};

pub fn settings(
    app: &LutmaApp,
    appearance: Appearance,
    palette: Palette,
    cx: &mut Context<LutmaApp>,
) -> Div {
    let follow_system = app.follow_system;

    let toggle_background = if follow_system {
        palette.primary.default
    } else {
        palette.border
    };

    let thumb_color = if follow_system {
        palette.on_primary
    } else {
        palette.background.default
    };

    let toggle = div()
        .id("follow-system")
        .w(px(44.0))
        .h(px(24.0))
        .p(px(3.0))
        .rounded_full()
        .bg(toggle_background.rgb())
        .flex()
        .items_center()
        .cursor_pointer()
        .on_click(cx.listener(|this, _, window, cx| {
            this.toggle_system_theme(window);
            cx.notify();
        }))
        .child(
            div()
                .w(px(18.0))
                .h(px(18.0))
                .rounded_full()
                .bg(thumb_color.rgb()),
        );

    let toggle = if follow_system {
        toggle.justify_end()
    } else {
        toggle.justify_start()
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .p_8()
        .gap_6()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().text_3xl().child("Settings"))
                .child(
                    div()
                        .text_color(palette.foreground.muted.rgb())
                        .child("Manage your Lutma preferences."),
                ),
        )
        .child(div().h(px(1.0)).w_full().bg(palette.border.rgb()))
        .child(div().text_2xl().child("Appearance"))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child("Follow system theme")
                        .child(
                            div()
                                .text_sm()
                                .text_color(palette.foreground.muted.rgb())
                                .child("Follow Windows appearance settings."),
                        ),
                )
                .child(toggle),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child("Color theme")
                .child(
                    div()
                        .w(px(180.0))
                        .px_3()
                        .py_2()
                        .border_1()
                        .border_color(palette.border.rgb())
                        .rounded_sm()
                        .bg(palette.background.muted.rgb())
                        .child(app.theme.name.clone()),
                ),
        )
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .child(div().py_2().child("Appearance mode"))
                .child(appearance_dropdown(app, appearance, palette, cx)),
        )
        .child(
            div()
                .text_sm()
                .text_color(palette.foreground.muted.rgb())
                .child(format!(
                    "{} {} | {}",
                    app.theme.name,
                    appearance.label(),
                    if follow_system { "System" } else { "Manual" },
                )),
        )
}
