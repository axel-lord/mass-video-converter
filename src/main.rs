//! Mass video conversion tool.

use ::clap::Parser;
use ::color_eyre::Result;
use ::mass_video_converter::{app::App, cli::Cli};

/// Entrypoint for application.
fn main() -> Result<()> {
    let cli = Cli::parse();
    ::color_eyre::install()?;
    let app = App::new(cli);
    ::ratatui::run(|terminal| ::smol::block_on(app.run(terminal)))
}

