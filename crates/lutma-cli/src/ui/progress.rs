use indicatif::{ProgressBar, ProgressStyle};

pub fn show_progress(total: u64) -> ProgressBar {
    let bar = ProgressBar::new(total);

    bar.set_style(
        ProgressStyle::with_template("{spinner:.cyan} {bar:20.blue} {pos}/{len}")
            .expect("Invalid progress bar template")
            .progress_chars("█░"),
    );

    bar
}
