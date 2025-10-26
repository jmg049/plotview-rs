# PlotView-RS API Guide

A comprehensive guide to using plotview-rs for displaying interactive HTML plots in a lightweight GUI viewer.

## Table of Contents

- [Overview](#overview)
- [Installation](#installation)
- [Command Line Interface](#command-line-interface)
- [Rust Library API](#rust-library-api)
- [Python Integration](#python-integration)
- [Advanced Features](#advanced-features)
- [Examples](#examples)
- [Error Handling](#error-handling)
- [Configuration](#configuration)

## Overview

PlotView-RS is a lightweight, cross-platform GUI viewer for HTML plots designed to provide a Matplotlib-like viewing experience. It features:

- **Embedded WebView** - Renders interactive plots directly in the application
- **Live Reload** - Automatically updates when source files change
- **Subprocess Integration** - Easy integration with Python, R, and other languages
- **Cross-Platform** - Works on Linux, macOS, and Windows
- **Minimal Dependencies** - Fast startup and low resource usage

## Installation

### From Source

```bash
git clone https://github.com/your-repo/plotview-rs
cd plotview-rs
cargo build --release
```

### Using Cargo

```bash
cargo install plotview-rs
```

## Command Line Interface

### Basic Usage

```bash
# Display HTML file
plotview-rs --file plot.html

# Display with custom title and size
plotview-rs --file plot.html --title "My Plot" --width 1200 --height 800

# Enable live reload (auto-refresh when file changes)
plotview-rs --file plot.html --watch

# Display HTML content directly
plotview-rs --content "<h1>Hello World</h1>" --title "Test"

# Open file chooser dialog
plotview-rs --select
```

### Command Line Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--file` | `-f` | Path to HTML file to display | - |
| `--content` | `-c` | HTML content to display directly | - |
| `--title` | `-t` | Window title | "PlotView" |
| `--width` | - | Window width in pixels | 800 |
| `--height` | - | Window height in pixels | 600 |
| `--watch` | - | Enable auto-reload when file changes | false |
| `--select` | - | Open file chooser dialog | false |

### Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl+O` | Open file |
| `Ctrl+R` | Reload content |
| `Ctrl+S` | Save as PNG |
| `Ctrl+Q` | Quit application |

## Rust Library API

### Adding to Your Project

```toml
[dependencies]
plotview-rs = "0.1.0"
anyhow = "1.0"
```

### Basic Usage

```rust
use plotview_rs::{ViewerArgs, launch_viewer_managed};

fn main() -> anyhow::Result<()> {
    let html_content = r#"
    <!DOCTYPE html>
    <html>
    <head>
        <script src="https://cdn.plot.ly/plotly-latest.min.js"></script>
    </head>
    <body>
        <div id="plot" style="width:100%;height:400px;"></div>
        <script>
            var data = [{
                x: [1, 2, 3, 4],
                y: [10, 11, 12, 13],
                type: 'scatter'
            }];
            Plotly.newPlot('plot', data);
        </script>
    </body>
    </html>
    "#;

    let mut handle = launch_viewer_managed(
        ViewerArgs::new()
            .content(html_content)
            .title("My Plot")
            .size(900, 600)
            .watch(true)
    )?;

    // Wait for the viewer to close
    handle.wait()?;
    Ok(())
}
```

### ViewerArgs Builder Pattern

```rust
let args = ViewerArgs::new()
    .file("/path/to/plot.html")           // Set file path
    .content("<html>...</html>")          // Or set HTML content
    .title("Interactive Plot")            // Set window title
    .size(1200, 800)                     // Set window dimensions
    .watch(true);                        // Enable live reload
```

### Launch Functions

#### `launch_viewer(args: ViewerArgs) -> anyhow::Result<Child>`

Basic process spawning that returns a `std::process::Child`.

```rust
use plotview_rs::{launch_viewer, ViewerArgs};

let child = launch_viewer(
    ViewerArgs::new().file("plot.html")
)?;

// Process is running in background
println!("Viewer PID: {}", child.id());
```

#### `launch_viewer_managed(args: ViewerArgs) -> anyhow::Result<ViewerHandle>`

Enhanced process management with `ViewerHandle`.

```rust
use plotview_rs::{launch_viewer_managed, ViewerArgs};

let mut handle = launch_viewer_managed(
    ViewerArgs::new().file("plot.html")
)?;

// Check if still running
if handle.is_running() {
    println!("Viewer is active");
}

// Wait for completion
let exit_status = handle.wait()?;

// Or terminate early
handle.kill()?;
```

### Convenience Functions

```rust
use plotview_rs::{show_html, show_file, show_file_with_watch};

// Quick HTML display
let process = show_html("<h1>Hello World</h1>")?;

// Quick file display
let process = show_file("plot.html")?;

// File with auto-reload
let process = show_file_with_watch("plot.html")?;
```

### ViewerHandle API

The `ViewerHandle` provides advanced process management:

```rust
impl ViewerHandle {
    /// Check if the viewer process is still running
    pub fn is_running(&mut self) -> bool;

    /// Wait for the viewer to close
    pub fn wait(&mut self) -> std::io::Result<std::process::ExitStatus>;

    /// Terminate the viewer process
    pub fn kill(&mut self) -> std::io::Result<()>;

    /// Get the process ID
    pub fn id(&self) -> u32;
}
```

## Python Integration

### Installation

Copy `plotview.py` to your project or install as a module:

```python
# Copy the plotview.py file to your project
import plotview
```

### Basic Usage

```python
import plotview

# Simple HTML content
html = """
<!DOCTYPE html>
<html>
<head>
    <script src="https://cdn.plot.ly/plotly-latest.min.js"></script>
</head>
<body>
    <div id="myPlot" style="width:100%;height:400px;"></div>
    <script>
        var data = [{
            x: [1, 2, 3, 4, 5],
            y: [1, 4, 9, 16, 25],
            type: 'scatter'
        }];
        Plotly.newPlot('myPlot', data);
    </script>
</body>
</html>
"""

# Launch viewer
process = plotview.show_html(html, title="Python Demo", width=800, height=600)

# Wait for user to close
process.wait()
```

### Plotly Integration

```python
import plotly.graph_objects as go
import plotview

# Create Plotly figure
fig = go.Figure()
fig.add_trace(go.Scatter(x=[1, 2, 3, 4], y=[10, 11, 12, 13]))
fig.update_layout(title="My Plot")

# Display in plotview-rs
process = plotview.show_plotly(fig, title="Plotly Demo")
```

### Advanced Python Usage

```python
import plotview

# Create managed viewer instance
viewer = plotview.PlotViewer()

# Launch with file watching
process = viewer.show_file("plot.html", watch=True)

# Check status
if process.poll() is None:
    print("Viewer is running")

# Clean up when done
viewer.cleanup()
```

### Python API Reference

```python
class PlotViewer:
    def __init__(self, binary_path: Optional[str] = None)

    def show_html(self, html_content: str, **kwargs) -> subprocess.Popen
    def show_file(self, file_path: str, **kwargs) -> subprocess.Popen
    def show_plotly(self, fig, **kwargs) -> subprocess.Popen
    def cleanup(self)

# Convenience functions
def show_html(html_content: str, **kwargs) -> subprocess.Popen
def show_file(file_path: str, **kwargs) -> subprocess.Popen
def show_plotly(fig, **kwargs) -> subprocess.Popen
```

## Advanced Features

### Live Reload

Enable automatic reloading when source files change:

```rust
let handle = launch_viewer_managed(
    ViewerArgs::new()
        .file("plot.html")
        .watch(true)  // Enable live reload
)?;
```

The viewer will automatically detect file changes and refresh the display.

### Multiple Viewers

Launch multiple viewer instances simultaneously:

```rust
let mut handles = Vec::new();

for i in 0..3 {
    let handle = launch_viewer_managed(
        ViewerArgs::new()
            .content(&format!("<h1>Plot {}</h1>", i))
            .title(&format!("Plot {}", i))
    )?;
    handles.push(handle);
}

// Wait for all to complete
for mut handle in handles {
    handle.wait()?;
}
```

### Process Management

```rust
let mut handle = launch_viewer_managed(args)?;

// Monitor the process
loop {
    if !handle.is_running() {
        println!("Viewer has closed");
        break;
    }

    // Do other work...
    std::thread::sleep(std::time::Duration::from_secs(1));
}
```

## Examples

### Example 1: Basic Plotly Chart

```rust
use plotview_rs::{launch_viewer_managed, ViewerArgs};

fn create_plotly_html() -> String {
    r#"
    <!DOCTYPE html>
    <html>
    <head>
        <script src="https://cdn.plot.ly/plotly-latest.min.js"></script>
    </head>
    <body>
        <div id="myPlot" style="width:100%;height:500px;"></div>
        <script>
            var trace1 = {
                x: [1, 2, 3, 4],
                y: [10, 11, 12, 13],
                type: 'scatter',
                name: 'Trace 1'
            };

            var trace2 = {
                x: [1, 2, 3, 4],
                y: [16, 15, 14, 13],
                type: 'scatter',
                name: 'Trace 2'
            };

            var layout = {
                title: 'My First Plot',
                xaxis: { title: 'X Axis' },
                yaxis: { title: 'Y Axis' }
            };

            Plotly.newPlot('myPlot', [trace1, trace2], layout);
        </script>
    </body>
    </html>
    "#.to_string()
}

fn main() -> anyhow::Result<()> {
    let html = create_plotly_html();

    let mut handle = launch_viewer_managed(
        ViewerArgs::new()
            .content(&html)
            .title("Plotly Example")
            .size(1000, 700)
    )?;

    handle.wait()?;
    Ok(())
}
```

### Example 2: File Watching Development Workflow

```rust
use plotview_rs::{launch_viewer_managed, ViewerArgs};
use std::fs;
use std::io::Write;

fn main() -> anyhow::Result<()> {
    // Create a plot file
    let plot_content = r#"
    <!DOCTYPE html>
    <html>
    <head>
        <script src="https://cdn.plot.ly/plotly-latest.min.js"></script>
    </head>
    <body>
        <div id="plot" style="width:100%;height:400px;"></div>
        <script>
            var data = [{
                x: [1, 2, 3],
                y: [1, 4, 9],
                type: 'scatter'
            }];
            Plotly.newPlot('plot', data, {title: 'Live Reload Demo'});
        </script>
    </body>
    </html>
    "#;

    fs::write("live_plot.html", plot_content)?;

    // Launch with live reload
    let mut handle = launch_viewer_managed(
        ViewerArgs::new()
            .file("live_plot.html")
            .title("Live Reload Demo")
            .watch(true)
    )?;

    // Simulate updates
    std::thread::spawn(|| {
        for i in 1..=5 {
            std::thread::sleep(std::time::Duration::from_secs(3));

            let updated_content = format!(r#"
            <!DOCTYPE html>
            <html>
            <head>
                <script src="https://cdn.plot.ly/plotly-latest.min.js"></script>
            </head>
            <body>
                <div id="plot" style="width:100%;height:400px;"></div>
                <script>
                    var data = [{{
                        x: [1, 2, 3, 4, {}],
                        y: [1, 4, 9, 16, {}],
                        type: 'scatter'
                    }}];
                    Plotly.newPlot('plot', data, {{title: 'Live Reload Demo - Update {}'}});
                </script>
            </body>
            </html>
            "#, i + 4, (i + 4) * (i + 4), i);

            let _ = fs::write("live_plot.html", updated_content);
            println!("Updated plot {}", i);
        }
    });

    handle.wait()?;
    Ok(())
}
```

### Example 3: Python Integration

```python
#!/usr/bin/env python3
"""
Example: Creating and displaying plots with Python
"""

import plotview
import json
import time

def create_plotly_data():
    """Create Plotly-compatible data structure"""
    return {
        "data": [
            {
                "x": [1, 2, 3, 4, 5],
                "y": [1, 4, 9, 16, 25],
                "type": "scatter",
                "mode": "lines+markers",
                "name": "x²"
            },
            {
                "x": [1, 2, 3, 4, 5],
                "y": [1, 8, 27, 64, 125],
                "type": "scatter",
                "mode": "lines+markers",
                "name": "x³"
            }
        ],
        "layout": {
            "title": "Python Generated Plot",
            "xaxis": {"title": "X Values"},
            "yaxis": {"title": "Y Values"}
        }
    }

def create_html_with_data(plot_data):
    """Generate HTML with embedded Plotly data"""
    return f"""
    <!DOCTYPE html>
    <html>
    <head>
        <script src="https://cdn.plot.ly/plotly-latest.min.js"></script>
    </head>
    <body>
        <div id="myPlot" style="width:100%;height:500px;"></div>
        <script>
            var plotData = {json.dumps(plot_data)};
            Plotly.newPlot('myPlot', plotData.data, plotData.layout);
        </script>
    </body>
    </html>
    """

def main():
    print("🐍 Python PlotView Demo")

    # Create plot data
    plot_data = create_plotly_data()
    html_content = create_html_with_data(plot_data)

    # Display the plot
    print("📊 Launching plot viewer...")
    process = plotview.show_html(
        html_content,
        title="Python Demo",
        width=1000,
        height=700
    )

    print(f"✅ Viewer launched with PID: {process.pid}")
    print("👀 Plot is now displayed in viewer window")

    # Wait for user to close
    process.wait()
    print("✅ Demo completed!")

if __name__ == "__main__":
    main()
```

## Error Handling

### Rust Error Handling

```rust
use plotview_rs::{launch_viewer_managed, ViewerArgs};
use anyhow::Result;

fn display_plot() -> Result<()> {
    let handle = launch_viewer_managed(
        ViewerArgs::new()
            .file("nonexistent.html")
            .title("Error Demo")
    );

    match handle {
        Ok(mut h) => {
            println!("Viewer launched successfully");
            h.wait()?;
        }
        Err(e) => {
            eprintln!("Failed to launch viewer: {}", e);
            // Handle specific error cases
            if e.to_string().contains("No such file") {
                eprintln!("File not found - please check the path");
            }
        }
    }

    Ok(())
}
```

### Python Error Handling

```python
import plotview

try:
    process = plotview.show_file("nonexistent.html")
except plotview.PlotViewError as e:
    print(f"PlotView error: {e}")
except Exception as e:
    print(f"Unexpected error: {e}")
```

## Configuration

### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `PLOTVIEW_BINARY` | Path to plotview-rs binary | Auto-detected |
| `PLOTVIEW_DEFAULT_WIDTH` | Default window width | 800 |
| `PLOTVIEW_DEFAULT_HEIGHT` | Default window height | 600 |

### Build-time Configuration

```toml
# Cargo.toml
[features]
default = ["watch", "menu"]
watch = ["notify"]     # File watching support
menu = []              # Menu bar support
```

## Best Practices

### Performance

1. **Reuse Viewer Instances**: For multiple plots, consider reusing the same viewer process
2. **Optimize HTML**: Minimize HTML content size for faster loading
3. **Use CDN Resources**: Link to external CSS/JS rather than embedding

### Development Workflow

1. **Enable Live Reload**: Use `--watch` during development
2. **Use Meaningful Titles**: Help identify multiple viewer windows
3. **Process Management**: Always clean up processes in long-running applications

### Security

1. **Validate HTML Content**: Sanitize any user-provided HTML
2. **File Path Validation**: Ensure file paths are safe and accessible
3. **Process Limits**: Limit the number of concurrent viewer processes

## Troubleshooting

### Common Issues

**Binary Not Found**
```bash
# Solution: Ensure plotview-rs is in PATH or specify full path
export PATH=$PATH:/path/to/plotview-rs
```

**Display Issues on Linux**
```bash
# Solution: Ensure DISPLAY is set correctly
export DISPLAY=:0
```

**Permission Errors**
```bash
# Solution: Check file permissions
chmod +x plotview-rs
```

### Debug Mode

Enable verbose logging:

```bash
RUST_LOG=debug plotview-rs --file plot.html
```

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

This project is licensed under the MIT License - see [LICENSE](LICENSE) for details.