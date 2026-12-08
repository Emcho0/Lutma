use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

pub fn show_progress() {
    let bar = ProgressBar::new(1000);
    bar.set_style(
        ProgressStyle::with_template("{spinner:.yellow} {bar:50.blue}")
            .expect("Invalid progress bar template")
            .progress_chars("█░"),
    );
    for _ in 0..100 {
        bar.inc(10);
        std::thread::sleep(Duration::from_millis(30));
    }

    bar.finish_and_clear();
}
