use lutma_core::theme::ThemeResult;

#[cfg(target_os = "windows")]
use {
    indicatif::MultiProgress,
    lutma_core::theme::{ThemeManager, ThemeRegistry, windows_terminal::WindowsTerminal},
    std::{
        collections::HashSet,
        time::{Duration, Instant},
    },
};

#[cfg(target_os = "windows")]
pub fn apply(app: Option<&str>, selectors: &[String]) -> ThemeResult<()> {
    let start = Instant::now();

    let app = app.ok_or("Specify an application using --app")?;

    if app != "wt" {
        return Err(format!("Unsupported application: {app}").into());
    }

    let registry = ThemeRegistry::load()?;

    let mut selected = Vec::new();
    let mut seen = HashSet::new();

    // Resolve all themes before applying them.
    for selector in selectors {
        let theme = registry
            .find(app, selector)
            .ok_or_else(|| format!("Theme '{selector}' is not available for {app}"))?;

        let name = theme.id();

        // Prevent duplicate applications.
        if seen.insert(name.clone()) {
            selected.push((name, theme));
        }
    }

    crate::ui::status::show_status("Applying themes");

    let progress = MultiProgress::new();

    let total = progress.add(crate::ui::progress::show_progress(selected.len() as u64));

    total.enable_steady_tick(Duration::from_millis(80));
    total.force_draw();

    let mut results = Vec::new();

    // Apply themes sequentially to avoid concurrent settings modifications.
    for (name, theme) in selected {
        let result = WindowsTerminal::apply_theme(std::slice::from_ref(theme));

        total.inc(1);
        total.force_draw();

        results.push((name, result));
    }

    // Preserve the completed progress bar.
    total.disable_steady_tick();
    total.finish();
    total.force_draw();

    let mut failed = 0;

    // Display application results.
    for (name, result) in results {
        match result {
            Ok(()) => {
                println!("Successfully applied {name}");
            }

            Err(error) => {
                eprintln!("Failed to apply {name}: {error}");
                failed += 1;
            }
        }
    }

    crate::ui::execution::show_execution_time(start);

    if failed > 0 {
        return Err(format!("{failed} theme applications failed").into());
    }

    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn apply(_app: Option<&str>, _selectors: &[String]) -> ThemeResult<()> {
    Err("No supported theme applications on this platform".into())
}
