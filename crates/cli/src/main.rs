use std::process::ExitCode;

use clap::Parser;

mod license;

#[derive(Parser)]
#[command(version, about = "Phase command-line interface")]
struct Cli {
    /// Set a personal Symbolica key, overriding SYMBOLICA_LICENSE in the environment and .env.
    #[arg(long, visible_alias = "symbolica-license", value_name = "KEY")]
    license: Option<String>,

    /// Check the Symbolica license and exit. A missing or invalid key returns a nonzero exit code.
    #[arg(long)]
    check_license: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    // Symbolica requires the key before the first expression is parsed.
    if let Err(error) = license::configure(cli.license, cli.check_license) {
        eprintln!("error: {error}");
        return ExitCode::FAILURE;
    }

    if cli.check_license {
        println!("Symbolica license active.");
    } else {
        println!("Phase {}", phase_core::VERSION);
    }

    ExitCode::SUCCESS
}
