use std::time::Instant;

/// Displays the elapsed execution time.
pub fn show_execution_time(start: Instant) {
    println!("Completed in {:.3}s", start.elapsed().as_secs_f64());
}
