use lutma_core::theme::ThemeResult;

#[cfg(target_os = "windows")]
use {
    indicatif::{MultiProgress, ProgressBar, ProgressStyle},
    lutma_core::theme::{
        ThemeManager, ThemeRegistry,
        windows_terminal::WindowsTerminal,
    },
    std::{
        collections::HashSet,
        thread,
        time::{Duration, Instant},
    },
};

#[cfg(target_os = "windows")]
pub fn add(app: Option<&str>, selectors: &[String]) -> ThemeResult<()> {
    let start = Instant::now();

    let app = app.ok_or("Specify an application using --app")?;

    if app != "wt" {
        return Err(format!("Unsupported application: {app}").into());
    }

    let registry = ThemeRegistry::load()?;

    let mut selected = Vec::new();
    let mut seen = HashSet::new();

    // Resolve all themes before installation.
    for selector in selectors {
        let theme = registry
            .find(app, selector)
            .ok_or_else(|| {
                format!("Theme '{selector}' is not available for {app}")
            })?;

        let name = theme.id();

        // Prevent duplicate installations.
        if seen.insert(name.clone()) {
            selected.push((name, theme));
        }
    }

    crate::ui::status::show_status("Adding themes");

    let progress = MultiProgress::new();

    let total = progress.add(
        crate::ui::progress::show_progress(selected.len() as u64),
    );

    // Display the progress bar before starting installations.
    total.enable_steady_tick(Duration::from_millis(80));
    total.force_draw();

    let style = ProgressStyle::with_template("{spinner:.cyan} {msg}")?
        .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏ ");

    let mut results = Vec::new();

    // Limit concurrent installations to four themes.
    for batch in selected.chunks(4) {
        let batch_results = thread::scope(|scope| {
            let mut workers = Vec::new();

            for (name, theme) in batch {
                let name = name.as_str();
                let theme = *theme;

                let spinner = progress.add(ProgressBar::new_spinner());

                spinner.set_style(style.clone());
                spinner.set_message(format!("Adding {name}"));
                spinner.enable_steady_tick(Duration::from_millis(80));
                spinner.force_draw();

                let worker_total = total.clone();
                let worker_spinner = spinner.clone();

                let worker = scope.spawn(move || {
                    let result =
                        WindowsTerminal::add_theme(std::slice::from_ref(theme))
                            .map_err(|error| error.to_string());

                    worker_spinner.finish_and_clear();

                    // Update progress after completing the installation.
                    worker_total.inc(1);
                    worker_total.force_draw();

                    result
                });

                workers.push((name, worker, spinner));
            }

            workers
                .into_iter()
                .map(|(name, worker, spinner)| {
                    let result = worker.join().unwrap_or_else(|_| {
                        spinner.finish_and_clear();

                        total.inc(1);
                        total.force_draw();

                        Err("Installation thread panicked".to_string())
                    });

                    (name, result)
                })
                .collect::<Vec<_>>()
        });

        results.extend(batch_results);
    }

    // Preserve the completed progress bar.
    total.disable_steady_tick();
    total.finish();
    total.force_draw();

    let mut failed = 0;

    // Display installation results after all workers have finished.
    for (name, result) in results {
        match result {
            Ok(()) => {
                println!("Successfully added {name}");
            }

            Err(error) => {
                eprintln!("Failed to add {name}: {error}");
                failed += 1;
            }
        }
    }

    crate::ui::execution::show_execution_time(start);

    if failed > 0 {
        return Err(format!("{failed} theme installations failed").into());
    }

    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn add(_app: Option<&str>, _selectors: &[String]) -> ThemeResult<()> {
    Err("No supported theme applications on this platform".into())
}