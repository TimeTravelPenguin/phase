use std::process::ExitCode;

use clap_verbosity_flag::{InfoLevel, Verbosity};
use tracing::level_filters::LevelFilter;
use tracing_subscriber::{filter::Targets, prelude::*};

use crate::cli::{Cli, Command};

mod cli;
mod license;
mod render;

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn init_diagnostics(verbosity: Verbosity<InfoLevel>) {
    let level = if verbosity.is_present() {
        verbosity.tracing_level_filter()
    } else if std::env::var("PHASE_LOG").as_deref() == Ok("debug") {
        LevelFilter::DEBUG
    } else {
        return;
    };

    let targets = Targets::new()
        .with_target("phase_cli", level)
        .with_target("phase_core", level);
    let output = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .without_time();

    tracing_subscriber::registry()
        .with(targets)
        .with(output)
        .init();
}

fn run(cli: Cli) -> Result<(), String> {
    if cli.check_license && cli.command.is_some() {
        return Err("--check-license cannot be combined with a command".into());
    }

    // Subscribe before Symbolica can install its own default subscriber.
    init_diagnostics(cli.verbosity);

    // Symbolica requires the key before the first expression is parsed.
    license::configure(cli.license, cli.check_license)?;

    match cli.command {
        Some(Command::Render(render)) => render.run()?,
        None if cli.check_license => println!("Symbolica license active."),
        None => println!("Phase {}", phase_core::VERSION),
    }

    Ok(())
}
