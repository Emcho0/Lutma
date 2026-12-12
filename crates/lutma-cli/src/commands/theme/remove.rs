use lutma_core::theme::ThemeResult;

#[cfg(target_os = "windows")]
use {
    lutma_core::theme::{ThemeManager, ThemeRegistry, windows_terminal::WindowsTerminal},
    std::{collections::HashSet, time::Instant},
};

#[cfg(target_os = "windows")]
pub fn remove(app: Option<&str>, selectors: &[String]) -> ThemeResult<()> {
    let start = Instant::now();

    let app = app.ok_or("Specify an application using --app")?;

    if app != "wt" {
        return Err(format!("Unsupported application: {app}").into());
    }

    let registry = ThemeRegistry::load()?;

    let mut selected = Vec::new();
    let mut seen = HashSet::new();

    // Resolve all themes before removal.
    for selector in selectors {
        let theme = registry
            .find(app, selector)
            .ok_or_else(|| format!("Theme '{selector}' is not available for {app}"))?;

        let name = theme.id();

        // Prevent duplicate removals.
        if seen.insert(name.clone()) {
            selected.push((name, theme));
        }
    }

    crate::ui::status::show_status("Removing themes");

    let mut failed = 0;

    // Remove themes sequentially.
    for (name, theme) in selected {
        match WindowsTerminal::remove_theme(std::slice::from_ref(theme)) {
            Ok(()) => {
                println!("Successfully removed {name}");
            }

            Err(error) => {
                eprintln!("Failed to remove {name}: {error}");
                failed += 1;
            }
        }
    }

    crate::ui::execution::show_execution_time(start);

    if failed > 0 {
        return Err(format!("{failed} theme removals failed").into());
    }

    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn remove(_app: Option<&str>, _selectors: &[String]) -> ThemeResult<()> {
    Err("No supported theme applications on this platform".into())
}
