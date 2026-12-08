use clap::{Parser, Subcommand};
mod commands;
mod ui;
use lutma_core::Numbers;

#[derive(Subcommand)]
enum Commands {
    /// Adds two numbers
    Add {
        #[arg(allow_negative_numbers = true)]
        num1: i64,
        #[arg(allow_negative_numbers = true)]
        num2: i64,
    },
    /// Subtracts two numbers
    Sub {
        #[arg(allow_negative_numbers = true)]
        num1: i64,
        #[arg(allow_negative_numbers = true)]
        num2: i64,
    },
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

fn main() {
    let args = Cli::parse();

    match args.command {
        Commands::Add { num1, num2 } => {
            let numbers = Numbers::new(num1, num2);
            ui::status::show_status("Addition");
            ui::progress::show_progress();
            commands::addition::add(&numbers);
        }
        Commands::Sub { num1, num2 } => {
            let numbers = Numbers::new(num1, num2);
            ui::status::show_status("Subtraction");
            ui::progress::show_progress();
            commands::subtraction::sub(&numbers);
        }
    }
}
