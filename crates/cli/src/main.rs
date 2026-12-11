use std::process::ExitCode;

use clap::{Parser, Subcommand};

mod license;
mod render;

#[derive(Parser)]
#[command(version, about = "Phase command-line interface")]
struct Cli {
    /// Set a personal Symbolica key, overriding SYMBOLICA_LICENSE in the environment and .env.
    #[arg(
        long,
        global = true,
        visible_alias = "symbolica-license",
        value_name = "KEY"
    )]
    license: Option<String>,

    /// Check the Symbolica license and exit. A missing or invalid key returns a nonzero exit code.
    #[arg(long)]
    check_license: bool,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Render a complex expression as an RGB8 phase portrait in PNG format.
    Render(render::Render),
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    if cli.check_license && cli.command.is_some() {
        return Err("--check-license cannot be combined with a command".into());
    }

    // Symbolica requires the key before the first expression is parsed.
    license::configure(cli.license, cli.check_license)?;
    match cli.command {
        Some(Command::Render(render)) => render.run()?,
        None if cli.check_license => println!("Symbolica license active."),
        None => println!("Phase {}", phase_core::VERSION),
    }
    Ok(())
}
