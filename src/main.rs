mod args;
mod viewer;

use args::Args;
use viewer::PlotViewer;
use clap::Parser;

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    if let Err(e) = args.validate() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    let viewer = PlotViewer::new(args);
    viewer.run()?;

    Ok(())
}
