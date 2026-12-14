use clap::{Parser, Subcommand};
use clap_verbosity_flag::{InfoLevel, Verbosity};

use crate::render;

#[derive(Parser)]
#[command(version, about = "Phase command-line interface")]
pub struct Cli {
    #[command(flatten)]
    pub verbosity: Verbosity<InfoLevel>,

    /// Set a personal Symbolica key, overriding SYMBOLICA_LICENSE in the environment and .env.
    #[arg(
        long,
        global = true,
        visible_alias = "symbolica-license",
        value_name = "KEY"
    )]
    pub license: Option<String>,

    /// Check the Symbolica license and exit. A missing or invalid key returns a nonzero exit code.
    #[arg(long)]
    pub check_license: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

impl Cli {
    pub fn parse() -> Self {
        <Self as Parser>::parse()
    }
}

#[derive(Subcommand)]
pub enum Command {
    /// Render a complex expression as an RGB8 phase portrait in PNG format.
    Render(render::Render),
}
