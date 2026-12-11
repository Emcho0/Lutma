use gpui::{Div, div, prelude::*, px};

use crate::{
    app::LutmaApp,
    theme::{Appearance, Palette},
};

pub fn appearance_dropdown(
    app: &LutmaApp,
    appearance: Appearance,
    palette: Palette,
    cx: &mut Context<LutmaApp>,
) -> Div {
    let mut dropdown = div().w(px(180.0)).flex().flex_col().gap_1();

    let trigger = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .px_3()
        .py_2()
        .border_1()
        .border_color(palette.border.rgb())
        .rounded_sm()
        .bg(palette.background.muted.rgb())
        .child(appearance.label());

    if app.follow_system {
        return dropdown.child(
            trigger
                .text_color(palette.foreground.muted.rgb())
                .child("System"),
        );
    }

    dropdown = dropdown.child(
        trigger
            .id("appearance-dropdown")
            .cursor_pointer()
            .child("v")
            .on_click(cx.listener(|this, _, _, cx| {
                this.dropdown_open = !this.dropdown_open;
                cx.notify();
            })),
    );

    if app.dropdown_open {
        let mut options = div()
            .w_full()
            .flex()
            .flex_col()
            .p_1()
            .gap_1()
            .border_1()
            .border_color(palette.border.rgb())
            .rounded_sm()
            .bg(palette.background.muted.rgb());

        for option in [Appearance::Light, Appearance::Dark] {
            let selected = option == appearance;

            let background = if selected {
                palette.primary.default
            } else {
                palette.background.muted
            };

            let foreground = if selected {
                palette.on_primary
            } else {
                palette.foreground.default
            };

            options = options.child(
                div()
                    .id(option.label())
                    .px_3()
                    .py_2()
                    .rounded_sm()
                    .bg(background.rgb())
                    .text_color(foreground.rgb())
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.manual_appearance = option;
                        this.dropdown_open = false;
                        cx.notify();
                    }))
                    .child(option.label()),
            );
        }

        dropdown = dropdown.child(options);
    }

    dropdown
}
