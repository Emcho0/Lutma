use clap::{Parser, Subcommand};
use std::process::ExitCode;

mod commands;
mod ui;

#[derive(Subcommand)]
enum Commands {
    /// Manage application themes
    Theme {
        #[arg(long, global = true)]
        app: Option<String>,

        #[command(subcommand)]
        command: ThemeCommands,
    },
}

#[derive(Subcommand)]
enum ThemeCommands {
    /// Install one or more themes
    Add {
        #[arg(value_name = "THEME[:VARIANT]", required = true)]
        themes: Vec<String>,
    },

    /// Apply an installed theme
    Apply {
        #[arg(value_name = "THEME[:VARIANT]")]
        theme: String,
    },

    /// Remove one or more installed themes
    Remove {
        #[arg(value_name = "THEME[:VARIANT]", required = true)]
        themes: Vec<String>,
    },
    /// List available or installed themes
    List {
        #[arg(long)]
        installed: bool,
    },
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

fn main() -> ExitCode {
    let args = Cli::parse();

    match args.command {
        Commands::Theme { app, command } => match command {
            ThemeCommands::Add { themes } => {
                match commands::theme::add::add(app.as_deref(), &themes) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(error) => {
                        eprintln!("Error: {error}");
                        ExitCode::FAILURE
                    }
                }
            }
            // Do not run these commands below, they are not implemented
            ThemeCommands::Apply { theme } => {
                eprintln!("Application pending: {theme}");
                ExitCode::FAILURE
            }

            ThemeCommands::Remove { themes } => {
                eprintln!("Removal pending: {themes:?}");
                ExitCode::FAILURE
            }
            ThemeCommands::List { installed } => {
                match commands::theme::list::list(app.as_deref(), installed) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(error) => {
                        eprintln!("Error: {error}");
                        ExitCode::FAILURE
                    }
                }
            }
        },
    }
}
