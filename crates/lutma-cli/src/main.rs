use clap::{Parser, Subcommand};
mod commands;

#[derive(Subcommand)]
enum Commands {
    /// Adds two numbers
    Add(Numbers),
    /// Subtracts two numbers
    Sub(Numbers),
}

/// Simple program that has number addition and subtraction
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Parser, Debug)]
struct Numbers {
    /// First number
    num1: i64,
    /// Second number
    num2: i64,
}

fn main() {
    let args = Cli::parse();

    match args.command {
        Commands::Add(args) => {
            println!(
                "Sum of {} and {} is: {}",
                args.num1,
                args.num2,
                commands::addition::add(args.num1, args.num2)
            );
        }
        Commands::Sub(args) => {
            println!(
                "Difference of {} and {} is: {}",
                args.num1,
                args.num2,
                commands::subtraction::sub(args.num1, args.num2)
            );
        }
    }
}
