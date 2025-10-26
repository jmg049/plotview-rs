use plotview_rs::{ViewerArgs, launch_viewer_managed, show_html, show_file_with_watch};
use std::thread;
use std::time::Duration;

fn main() -> anyhow::Result<()> {
    println!("🚀 PlotView Subprocess API Demo");

    // Example 1: Simple HTML content
    let html_content = r#"
<!DOCTYPE html>
<html>
<head>
    <title>API Demo</title>
    <script src="https://cdn.plot.ly/plotly-latest.min.js"></script>
</head>
<body>
    <div id="myPlot" style="width:100%;height:400px;"></div>
    <script>
        var data = [{
            x: [1, 2, 3, 4, 5],
            y: [2, 4, 8, 16, 32],
            type: 'scatter',
            mode: 'lines+markers',
            name: 'Exponential Growth'
        }];

        var layout = {
            title: 'API Demo - Generated from Rust!',
            xaxis: { title: 'X Values' },
            yaxis: { title: 'Y Values' }
        };

        Plotly.newPlot('myPlot', data, layout);
    </script>
</body>
</html>
    "#;

    println!("📊 Launching viewer with HTML content...");
    let mut handle = launch_viewer_managed(
        ViewerArgs::new()
            .content(html_content)
            .title("API Demo")
            .size(900, 650)
    )?;

    println!("✅ Viewer launched with PID: {}", handle.id());
    println!("⏳ Waiting 3 seconds...");
    thread::sleep(Duration::from_secs(3));

    if handle.is_running() {
        println!("✨ Viewer is still running");
        println!("🔄 Launching file watcher demo...");

        // Example 2: File with watching
        let _file_handle = show_file_with_watch("./test_plot.html")?;
        println!("👁️ File watcher demo launched");

        thread::sleep(Duration::from_secs(2));
        println!("🛑 Terminating first viewer...");
        handle.kill()?;
    }

    println!("✅ Demo completed!");
    Ok(())
}