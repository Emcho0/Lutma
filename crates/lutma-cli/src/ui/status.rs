use console::style;

pub fn show_status(operation: &str) {
    println!(
        "{} - {}",
        style("Lutma").cyan().bold(),
        style(operation).dim()
    );
}
