use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(name = "plotview-rs")]
#[command(about = "A lightweight GUI viewer for HTML plots")]
#[command(version)]
pub struct Args {
    #[arg(long, short = 'f', help = "Path to HTML file to display")]
    pub file: Option<String>,

    #[arg(long, short = 'c', help = "HTML content to display directly")]
    pub content: Option<String>,

    #[arg(long, short = 't', help = "Window title", default_value = "PlotView")]
    pub title: String,

    #[arg(long, help = "Window width", default_value = "800")]
    pub width: u32,

    #[arg(long, help = "Window height", default_value = "600")]
    pub height: u32,

    #[arg(long, help = "Open file chooser dialog to select HTML file")]
    pub select: bool,

    #[arg(long, help = "Enable auto-reload when file changes")]
    pub watch: bool,
}

impl Args {
    pub fn parse_args() -> Self {
        Self::parse()
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        // If --select is used, we don't need file or content
        if self.select {
            if self.file.is_some() || self.content.is_some() {
                anyhow::bail!("Cannot use --select with --file or --content");
            }
            return Ok(());
        }

        if self.file.is_none() && self.content.is_none() {
            anyhow::bail!("Either --file, --content, or --select must be specified");
        }

        if self.file.is_some() && self.content.is_some() {
            anyhow::bail!("Cannot specify both --file and --content");
        }

        if let Some(file_path) = &self.file {
            if !std::path::Path::new(file_path).exists() {
                anyhow::bail!("File does not exist: {}", file_path);
            }
        }

        Ok(())
    }
}