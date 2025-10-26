pub mod args;
pub mod viewer;

pub use args::Args;
pub use viewer::PlotViewer;

use std::process::{Child, Command};
use std::io::Write;

#[derive(Debug, Clone)]
pub struct ViewerArgs {
    pub file: Option<String>,
    pub content: Option<String>,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub watch: bool,
}

impl ViewerArgs {
    pub fn new() -> Self {
        Self {
            file: None,
            content: None,
            title: "PlotView".to_string(),
            width: 800,
            height: 600,
            watch: false,
        }
    }

    pub fn file<S: Into<String>>(mut self, path: S) -> Self {
        self.file = Some(path.into());
        self
    }

    pub fn content<S: Into<String>>(mut self, html: S) -> Self {
        self.content = Some(html.into());
        self
    }

    pub fn title<S: Into<String>>(mut self, title: S) -> Self {
        self.title = title.into();
        self
    }

    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn watch(mut self, enable: bool) -> Self {
        self.watch = enable;
        self
    }
}

impl Default for ViewerArgs {
    fn default() -> Self {
        Self::new()
    }
}

pub fn launch_viewer(args: ViewerArgs) -> anyhow::Result<Child> {
    // Try to find the binary - first check in same directory as current executable
    let mut binary_path = std::env::current_exe()?
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Could not determine binary directory"))?
        .join("plotview-rs");

    // If not found, try the target/release directory
    if !binary_path.exists() {
        binary_path = std::env::current_dir()?.join("target/release/plotview-rs");
    }

    // If still not found, try just "plotview-rs" and let PATH resolve it
    let binary_name = if binary_path.exists() {
        binary_path.to_string_lossy().to_string()
    } else {
        "plotview-rs".to_string()
    };

    let mut cmd = Command::new(&binary_name);
    cmd.arg("--title").arg(&args.title);
    cmd.arg("--width").arg(args.width.to_string());
    cmd.arg("--height").arg(args.height.to_string());

    if args.watch {
        cmd.arg("--watch");
    }

    if let Some(file_path) = &args.file {
        cmd.arg("--file").arg(file_path);
    } else if let Some(content) = &args.content {
        let temp_file = tempfile::NamedTempFile::new()?;
        temp_file.as_file().write_all(content.as_bytes())?;
        let temp_path = temp_file.path().to_string_lossy().to_string();

        cmd.arg("--file").arg(&temp_path);

        std::mem::forget(temp_file);
    } else {
        anyhow::bail!("Either file or content must be specified");
    }

    let child = cmd.spawn()?;
    Ok(child)
}

/// Convenience function to launch viewer with HTML content
pub fn show_html(content: &str) -> anyhow::Result<Child> {
    let args = ViewerArgs::new().content(content);
    launch_viewer(args)
}

/// Convenience function to launch viewer with HTML file
pub fn show_file(file_path: &str) -> anyhow::Result<Child> {
    let args = ViewerArgs::new().file(file_path);
    launch_viewer(args)
}

/// Launch viewer with file watching enabled
pub fn show_file_with_watch(file_path: &str) -> anyhow::Result<Child> {
    let args = ViewerArgs::new().file(file_path).watch(true);
    launch_viewer(args)
}

/// Launch viewer with HTML content and custom title/size
pub fn show_html_with_config(content: &str, title: &str, width: u32, height: u32) -> anyhow::Result<Child> {
    let args = ViewerArgs::new()
        .content(content)
        .title(title)
        .size(width, height);
    launch_viewer(args)
}

/// Process handle for managing viewer instances
pub struct ViewerHandle {
    child: Child,
    temp_file: Option<tempfile::NamedTempFile>,
}

impl ViewerHandle {
    pub fn new(child: Child) -> Self {
        Self {
            child,
            temp_file: None,
        }
    }

    pub fn with_temp_file(child: Child, temp_file: tempfile::NamedTempFile) -> Self {
        Self {
            child,
            temp_file: Some(temp_file),
        }
    }

    /// Check if the viewer process is still running
    pub fn is_running(&mut self) -> bool {
        match self.child.try_wait() {
            Ok(Some(_)) => false, // Process has finished
            Ok(None) => true,     // Process is still running
            Err(_) => false,      // Error checking status
        }
    }

    /// Wait for the viewer to close
    pub fn wait(&mut self) -> std::io::Result<std::process::ExitStatus> {
        self.child.wait()
    }

    /// Terminate the viewer process
    pub fn kill(&mut self) -> std::io::Result<()> {
        self.child.kill()
    }

    /// Get the process ID
    pub fn id(&self) -> u32 {
        self.child.id()
    }
}

/// Enhanced launch function that returns a ViewerHandle
pub fn launch_viewer_managed(args: ViewerArgs) -> anyhow::Result<ViewerHandle> {
    // Try to find the binary - first check in same directory as current executable
    let mut binary_path = std::env::current_exe()?
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Could not determine binary directory"))?
        .join("plotview-rs");

    // If not found, try the target/release directory
    if !binary_path.exists() {
        binary_path = std::env::current_dir()?.join("target/release/plotview-rs");
    }

    // If still not found, try just "plotview-rs" and let PATH resolve it
    let binary_name = if binary_path.exists() {
        binary_path.to_string_lossy().to_string()
    } else {
        "plotview-rs".to_string()
    };

    let mut cmd = Command::new(&binary_name);
    cmd.arg("--title").arg(&args.title);
    cmd.arg("--width").arg(args.width.to_string());
    cmd.arg("--height").arg(args.height.to_string());

    if args.watch {
        cmd.arg("--watch");
    }

    let temp_file = if let Some(file_path) = &args.file {
        cmd.arg("--file").arg(file_path);
        None
    } else if let Some(content) = &args.content {
        let temp_file = tempfile::NamedTempFile::new()?;
        temp_file.as_file().write_all(content.as_bytes())?;
        let temp_path = temp_file.path().to_string_lossy().to_string();
        cmd.arg("--file").arg(&temp_path);
        Some(temp_file)
    } else {
        anyhow::bail!("Either file or content must be specified");
    };

    let child = cmd.spawn()?;

    let handle = if let Some(temp_file) = temp_file {
        ViewerHandle::with_temp_file(child, temp_file)
    } else {
        ViewerHandle::new(child)
    };

    Ok(handle)
}