use gpui::{
    App, Bounds, Div, QuitMode, Subscription, TaskExt, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, size,
};

use gpui_platform::application;

use crate::{
    components::sidebar::sidebar,
    theme::{Appearance, Palette, Theme},
    views::settings::settings,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Modules,
    Themes,
    Packages,
    Settings,
}

impl Page {
    pub fn label(self) -> &'static str {
        match self {
            Self::Modules => "Modules",
            Self::Themes => "Themes",
            Self::Packages => "Packages",
            Self::Settings => "Settings",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Modules => "Manage your Lutma modules.",
            Self::Themes => "Manage themes for external applications.",
            Self::Packages => "Manage your installed packages.",
            Self::Settings => "Manage your Lutma preferences.",
        }
    }
}

pub struct LutmaApp {
    pub page: Page,
    pub theme: Theme,
    pub follow_system: bool,
    pub manual_appearance: Appearance,
    pub dropdown_open: bool,

    _appearance_subscription: Subscription,
}

impl LutmaApp {
    pub fn new(theme: Theme, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = Appearance::from_window(window);

        let subscription = cx.observe_window_appearance(window, |this, _, cx| {
            if this.follow_system {
                cx.notify();
            }
        });

        Self {
            page: Page::Modules,
            theme,
            follow_system: true,
            manual_appearance: appearance,
            dropdown_open: false,
            _appearance_subscription: subscription,
        }
    }

    pub fn appearance(&self, window: &Window) -> Appearance {
        if self.follow_system {
            Appearance::from_window(window)
        } else {
            self.manual_appearance
        }
    }

    pub fn toggle_system_theme(&mut self, window: &Window) {
        if self.follow_system {
            self.manual_appearance = self.appearance(window);
        }

        self.follow_system = !self.follow_system;
        self.dropdown_open = false;
    }

    pub fn navigate(&mut self, page: Page) {
        self.page = page;
        self.dropdown_open = false;
    }
}

impl Render for LutmaApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let appearance = self.appearance(window);
        let palette = self.theme.palette(appearance);

        let content = match self.page {
            Page::Settings => settings(self, appearance, palette, cx),
            page => placeholder(page, palette),
        };

        div()
            .size_full()
            .flex()
            .flex_row()
            .bg(palette.background.default.rgb())
            .text_color(palette.foreground.default.rgb())
            .child(sidebar(self.page, palette, cx))
            .child(div().flex_1().h_full().child(content))
    }
}

fn placeholder(page: Page, palette: Palette) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .p_8()
        .gap_2()
        .child(div().text_3xl().child(page.label()))
        .child(
            div()
                .text_color(palette.foreground.muted.rgb())
                .child(page.description()),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .child(div().text_2xl().child("Under development"))
                .child(
                    div()
                        .text_color(palette.foreground.muted.rgb())
                        .child("This page is not implemented yet."),
                ),
        )
}

pub fn run() {
    let theme = Theme::load().expect("Failed to load Lutma theme");

    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);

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
                move |window, cx| cx.new(|cx| LutmaApp::new(theme, window, cx)),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
