use lutma_core::theme::{ThemeManager, ThemeResult, windows_terminal::WindowsTerminal};

use tabled::{
    builder::Builder,
    settings::{
        Color, Style,
        object::{Cell, Rows},
        style::BorderColor,
    },
};

pub fn list(app: Option<&str>, installed_only: bool) -> ThemeResult<()> {
    crate::ui::status::show_status("Listing themes");

    let themes = match app {
        Some("wt") => WindowsTerminal::list_themes(installed_only)?,
        Some(app) => return Err(format!("Unsupported application: {app}").into()),
        None => return Err("Specify an application using --app".into()),
    };

    if themes.is_empty() {
        println!("No themes found.");
        return Ok(());
    }

    let mut builder = Builder::new();

    builder.push_record(["Theme", "App", "Installed"]);

    for (theme, installed) in &themes {
        builder.push_record([
            theme.display_name(),
            format!("{} ({})", theme.app_name(), theme.app_port()),
            if *installed {
                String::from("Yes")
            } else {
                String::from("No")
            },
        ]);
    }

    let mut table = builder.build();

    table
        .with(Style::rounded())
        .with(BorderColor::filled(Color::BOLD))
        .modify(Rows::first(), Color::FG_CYAN | Color::BOLD);

    for (index, (_, installed)) in themes.iter().enumerate() {
        let color = if *installed {
            Color::FG_GREEN
        } else {
            Color::FG_RED
        };

        table.modify(Cell::new(index + 1, 2), color);
    }

    println!("{table}");

    Ok(())
}
