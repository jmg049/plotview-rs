use gtk::prelude::*;
use gtk::{
    gdk, glib, Application, ApplicationWindow, Box, Label, Orientation,
    MenuBar, MenuItem, Menu, Fixed,
    gio, MessageDialog, DialogFlags, MessageType,
    ButtonsType, ResponseType, FileChooserDialog, FileChooserAction
};
use webkit2gtk::{WebView, WebViewExt};
use std::path::Path;
use std::cell::RefCell;
use std::rc::Rc;
use std::fs;
use notify::{Watcher, RecommendedWatcher, RecursiveMode, Event};
use std::sync::mpsc;
use std::time::Duration;
use crate::args::Args;

pub struct PlotViewer {
    app: Application,
    args: Args,
}

struct ViewerState {
    current_file: Option<String>,
    current_content: Option<String>,
    webview: Option<WebView>,
    window: ApplicationWindow,
    status_label: Option<Label>,
    _watcher: Option<RecommendedWatcher>,
}

impl PlotViewer {
    pub fn new(args: Args) -> Self {
        let app = Application::builder()
            .application_id("com.plotview.rs")
            .build();

        Self { app, args }
    }

    pub fn run(&self) -> anyhow::Result<()> {
        let args = self.args.clone();

        self.app.connect_activate(move |app| {
            if let Err(e) = Self::build_ui(app, &args) {
                Self::show_error_dialog(None, &format!("Failed to initialize: {}", e));
                app.quit();
            }
        });

        // Run with empty args to prevent GTK from parsing our command line
        self.app.run_with_args(&std::env::args().take(1).collect::<Vec<_>>());
        Ok(())
    }

    fn build_ui(app: &Application, args: &Args) -> anyhow::Result<()> {
        let window = ApplicationWindow::builder()
            .application(app)
            .title(&args.title)
            .default_width(args.width as i32)
            .default_height(args.height as i32)
            .build();

        // Enable resizing and standard window decorations
        window.set_resizable(true);

        // Don't use custom header bar to preserve standard window decorations
        // Instead, we'll add a menu bar to the main content area

        // Create menu bar
        let menu_bar = MenuBar::new();

        // File menu
        let file_menu = Menu::new();
        let file_menu_item = MenuItem::with_label("File");
        file_menu_item.set_submenu(Some(&file_menu));

        let open_item = MenuItem::with_label("Open File");
        let reload_item = MenuItem::with_label("Reload");
        let save_item = MenuItem::with_label("Save as PNG");
        let quit_item = MenuItem::with_label("Quit");

        file_menu.append(&open_item);
        file_menu.append(&reload_item);
        file_menu.append(&save_item);
        file_menu.append(&quit_item);

        // Window menu
        let window_menu = Menu::new();
        let window_menu_item = MenuItem::with_label("Window");
        window_menu_item.set_submenu(Some(&window_menu));

        let minimize_item = MenuItem::with_label("Minimize");
        let maximize_item = MenuItem::with_label("Maximize");
        let close_item = MenuItem::with_label("Close");

        window_menu.append(&minimize_item);
        window_menu.append(&maximize_item);
        window_menu.append(&close_item);

        menu_bar.append(&file_menu_item);
        menu_bar.append(&window_menu_item);

        // Create main container
        let main_box = Box::new(Orientation::Vertical, 0);
        main_box.pack_start(&menu_bar, false, false, 0);

        // Create Fixed container for WebView
        let webview_container = Fixed::new();
        webview_container.set_vexpand(true);
        webview_container.set_hexpand(true);

        // Create status label for reload indicators
        let status_label = Label::new(Some("Ready"));
        status_label.set_halign(gtk::Align::Start);
        status_label.set_margin_start(10);
        status_label.set_margin_end(10);
        status_label.set_margin_top(2);
        status_label.set_margin_bottom(2);

        // Create state first
        let state = Rc::new(RefCell::new(ViewerState {
            current_file: args.file.clone(),
            current_content: args.content.clone(),
            webview: None,
            window: window.clone(),
            status_label: Some(status_label.clone()),
            _watcher: None,
        }));

        // Connect menu items to actions
        open_item.connect_activate({
            let state = state.clone();
            move |_| {
                if let Err(e) = Self::show_file_chooser(state.clone()) {
                    eprintln!("Failed to show file chooser: {}", e);
                }
            }
        });

        reload_item.connect_activate({
            let state = state.clone();
            move |_| Self::reload_content(&state)
        });

        save_item.connect_activate({
            let state = state.clone();
            move |_| Self::save_as_png(&state)
        });

        quit_item.connect_activate({
            let state = state.clone();
            move |_| state.borrow().window.application().unwrap().quit()
        });

        minimize_item.connect_activate({
            let state = state.clone();
            move |_| state.borrow().window.iconify()
        });

        maximize_item.connect_activate({
            let state = state.clone();
            move |_| {
                let window = &state.borrow().window;
                if window.is_maximized() {
                    window.unmaximize();
                } else {
                    window.maximize();
                }
            }
        });

        close_item.connect_activate({
            let state = state.clone();
            move |_| state.borrow().window.close()
        });

        main_box.pack_start(&webview_container, true, true, 0);
        main_box.pack_start(&status_label, false, false, 0);

        // We need to show the window first, then create WebView
        window.add(&main_box);
        window.show_all();

        // Create WebView after window is shown
        let webview = Self::create_webview(&window, &webview_container, args, state.clone())?;
        state.borrow_mut().webview = Some(webview);

        // Set up keyboard shortcuts
        Self::setup_keyboard_shortcuts(&window, state.clone());

        // Set up menu actions
        Self::setup_menu_actions(app, state.clone());

        // Set up file watching if enabled
        if args.watch {
            Self::setup_file_watching(state.clone())?;
        }

        window.connect_delete_event(|window, _| {
            window.application().unwrap().quit();
            glib::Propagation::Proceed
        });

        // Handle file chooser mode
        if args.select {
            Self::show_file_chooser(state.clone())?;
        }

        Ok(())
    }

    fn create_webview(_window: &ApplicationWindow, fixed_container: &Fixed, args: &Args, _state: Rc<RefCell<ViewerState>>) -> anyhow::Result<WebView> {
        let html_content = Self::get_html_content(args)?;

        // Create WebView embedded in GTK Fixed container using webkit2gtk
        let webview = WebView::new();
        webview.load_html(&html_content, None);

        // Add WebView to Fixed container
        fixed_container.put(&webview, 0, 0);
        webview.set_size_request(args.width as i32, args.height as i32);
        webview.show_all();

        println!("🌐 Embedded WebView created in GTK Fixed container");

        Ok(webview)
    }

    fn get_html_content(args: &Args) -> anyhow::Result<String> {
        if let Some(content) = &args.content {
            Ok(content.clone())
        } else if let Some(file_path) = &args.file {
            fs::read_to_string(file_path)
                .map_err(|e| anyhow::anyhow!("Failed to read file {}: {}", file_path, e))
        } else {
            Ok("<html><body><h1>PlotView</h1><p>No content loaded. Use Ctrl+O to open a file.</p></body></html>".to_string())
        }
    }

    fn update_info_label(state: &Rc<RefCell<ViewerState>>, info_label: &Label, args: &Args) -> anyhow::Result<()> {
        let mut state_ref = state.borrow_mut();

        if let Some(file_path) = &args.file {
            state_ref.current_file = Some(file_path.clone());
            info_label.set_text(&format!("📁 Loaded: {}\n🌐 Click above to view your interactive plot", file_path));
        } else if let Some(_content) = &args.content {
            state_ref.current_content = args.content.clone();
            info_label.set_text("📝 Loaded inline HTML content\n🌐 Click above to view your interactive plot");
        }

        Ok(())
    }

    fn open_in_browser(state: &Rc<RefCell<ViewerState>>, args: &Args) -> anyhow::Result<()> {
        let state_ref = state.borrow();

        if let Some(file_path) = &state_ref.current_file {
            let abs_path = Path::new(file_path).canonicalize()?;
            let file_url = format!("file://{}", abs_path.display());
            webbrowser::open(&file_url)?;
            println!("🌐 Opened plot in browser: {}", file_path);
        } else if let Some(content) = &state_ref.current_content {
            let temp_file = tempfile::NamedTempFile::with_suffix(".html")?;
            std::fs::write(temp_file.path(), content)?;
            let file_url = format!("file://{}", temp_file.path().display());
            webbrowser::open(&file_url)?;
            println!("🌐 Opened inline content in browser");

            // Keep temp file alive for a bit
            std::thread::sleep(std::time::Duration::from_secs(1));
        } else {
            // Fallback to args
            if let Some(file_path) = &args.file {
                let abs_path = Path::new(file_path).canonicalize()?;
                let file_url = format!("file://{}", abs_path.display());
                webbrowser::open(&file_url)?;
            } else if let Some(content) = &args.content {
                let temp_file = tempfile::NamedTempFile::with_suffix(".html")?;
                std::fs::write(temp_file.path(), content)?;
                let file_url = format!("file://{}", temp_file.path().display());
                webbrowser::open(&file_url)?;
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }

        Ok(())
    }

    fn setup_keyboard_shortcuts(window: &ApplicationWindow, state: Rc<RefCell<ViewerState>>) {
        let state_clone = state.clone();
        window.connect_key_press_event(move |_, key| {
            let ctrl_pressed = key.state().contains(gdk::ModifierType::CONTROL_MASK);

            if ctrl_pressed {
                match key.keyval().name().as_deref() {
                    Some("s") | Some("S") => {
                        Self::save_as_png(&state_clone);
                        glib::Propagation::Stop
                    }
                    Some("r") | Some("R") => {
                        Self::reload_content(&state_clone);
                        glib::Propagation::Stop
                    }
                    Some("o") | Some("O") => {
                        if let Err(e) = Self::show_file_chooser(state_clone.clone()) {
                            eprintln!("Failed to show file chooser: {}", e);
                        }
                        glib::Propagation::Stop
                    }
                    Some("q") | Some("Q") => {
                        state_clone.borrow().window.application().unwrap().quit();
                        glib::Propagation::Stop
                    }
                    _ => glib::Propagation::Proceed
                }
            } else {
                glib::Propagation::Proceed
            }
        });
    }

    fn setup_menu_actions(app: &Application, state: Rc<RefCell<ViewerState>>) {
        // Save action
        let save_action = gio::SimpleAction::new("save", None);
        save_action.connect_activate({
            let state = state.clone();
            move |_, _| Self::save_as_png(&state)
        });
        app.add_action(&save_action);

        // Reload action
        let reload_action = gio::SimpleAction::new("reload", None);
        reload_action.connect_activate({
            let state = state.clone();
            move |_, _| Self::reload_content(&state)
        });
        app.add_action(&reload_action);

        // Open action
        let open_action = gio::SimpleAction::new("open", None);
        open_action.connect_activate({
            let state = state.clone();
            move |_, _| {
                if let Err(e) = Self::show_file_chooser(state.clone()) {
                    eprintln!("Failed to show file chooser: {}", e);
                }
            }
        });
        app.add_action(&open_action);

        // Window control actions
        let minimize_action = gio::SimpleAction::new("minimize", None);
        minimize_action.connect_activate({
            let state = state.clone();
            move |_, _| {
                state.borrow().window.iconify();
            }
        });
        app.add_action(&minimize_action);

        let maximize_action = gio::SimpleAction::new("maximize", None);
        maximize_action.connect_activate({
            let state = state.clone();
            move |_, _| {
                let window = &state.borrow().window;
                if window.is_maximized() {
                    window.unmaximize();
                } else {
                    window.maximize();
                }
            }
        });
        app.add_action(&maximize_action);

        let close_action = gio::SimpleAction::new("close", None);
        close_action.connect_activate({
            let state = state.clone();
            move |_, _| {
                state.borrow().window.close();
            }
        });
        app.add_action(&close_action);

        // Quit action
        let quit_action = gio::SimpleAction::new("quit", None);
        quit_action.connect_activate({
            let state = state.clone();
            move |_, _| state.borrow().window.application().unwrap().quit()
        });
        app.add_action(&quit_action);
    }

    fn save_as_png(_state: &Rc<RefCell<ViewerState>>) {
        println!("Save as PNG requested (to be implemented in Sprint 3)");
        // TODO: Implement screenshot functionality
    }

    fn reload_content(state: &Rc<RefCell<ViewerState>>) {
        println!("🔄 Reload requested");
        if let Err(e) = Self::open_in_browser_from_state(state) {
            eprintln!("Failed to reload: {}", e);
        }
    }

    fn open_in_browser_from_state(state: &Rc<RefCell<ViewerState>>) -> anyhow::Result<()> {
        let state_ref = state.borrow();

        if let Some(file_path) = &state_ref.current_file {
            let abs_path = Path::new(file_path).canonicalize()?;
            let file_url = format!("file://{}", abs_path.display());
            webbrowser::open(&file_url)?;
            println!("🌐 Reloaded plot in browser: {}", file_path);
        } else if let Some(content) = &state_ref.current_content {
            let temp_file = tempfile::NamedTempFile::with_suffix(".html")?;
            std::fs::write(temp_file.path(), content)?;
            let file_url = format!("file://{}", temp_file.path().display());
            webbrowser::open(&file_url)?;
            println!("🌐 Reloaded inline content in browser");
            std::thread::sleep(std::time::Duration::from_secs(1));
        }

        Ok(())
    }

    fn show_file_chooser(state: Rc<RefCell<ViewerState>>) -> anyhow::Result<()> {
        let dialog = FileChooserDialog::new(
            Some("Select HTML file"),
            Some(&state.borrow().window),
            FileChooserAction::Open
        );
        dialog.add_button("_Cancel", ResponseType::Cancel);
        dialog.add_button("_Open", ResponseType::Accept);

        let state_clone = state.clone();
        dialog.connect_response(move |dialog, response| {
            if response == ResponseType::Accept {
                if let Some(file) = dialog.file() {
                    if let Some(path) = file.path() {
                        let path_str = path.to_string_lossy().to_string();
                        let mut state_ref = state_clone.borrow_mut();
                        state_ref.current_file = Some(path_str.clone());
                        state_ref.current_content = None;

                        println!("📁 Selected file: {}", path_str);

                        // Open in browser immediately
                        drop(state_ref);
                        if let Err(e) = Self::open_in_browser_from_state(&state_clone) {
                            eprintln!("Failed to open selected file: {}", e);
                        }
                    }
                }
            }
            dialog.close();
        });

        dialog.show();
        Ok(())
    }

    fn show_error_dialog(parent: Option<&ApplicationWindow>, message: &str) {
        if let Some(parent) = parent {
            let dialog = MessageDialog::new(
                Some(parent),
                DialogFlags::MODAL,
                MessageType::Error,
                ButtonsType::Ok,
                message
            );

            dialog.connect_response(|dialog, _| {
                dialog.close();
            });

            dialog.show();
        } else {
            eprintln!("Error: {}", message);
        }
    }

    fn setup_file_watching(state: Rc<RefCell<ViewerState>>) -> anyhow::Result<()> {
        let current_file = state.borrow().current_file.clone();

        if let Some(file_path) = current_file {
            let (tx, rx) = mpsc::channel();

            let mut watcher = RecommendedWatcher::new(
                move |result| {
                    if let Ok(event) = result {
                        if let Err(e) = tx.send(event) {
                            eprintln!("Failed to send file watch event: {}", e);
                        }
                    }
                },
                notify::Config::default(),
            )?;

            // Watch the file
            watcher.watch(Path::new(&file_path), RecursiveMode::NonRecursive)?;

            // Store the watcher to keep it alive
            state.borrow_mut()._watcher = Some(watcher);

            // Set up GTK timeout to check for file changes
            let state_clone = state.clone();
            glib::timeout_add_local(Duration::from_millis(100), move || {
                // Check for file change events
                if let Ok(event) = rx.try_recv() {
                    if matches!(event.kind, notify::EventKind::Modify(_)) {
                        println!("🔄 File changed, reloading...");

                        // Update status label to show reload activity
                        {
                            let borrowed = state_clone.borrow();
                            if let Some(status_label) = &borrowed.status_label {
                                status_label.set_text("🔄 Reloading...");
                            }
                        }

                        // Reload the file content and update WebView
                        let file_path_opt = {
                            let borrowed = state_clone.borrow();
                            borrowed.current_file.clone()
                        };

                        if let Some(file_path) = file_path_opt {
                            match fs::read_to_string(&file_path) {
                                Ok(content) => {
                                    // Update WebView if available
                                    {
                                        let borrowed = state_clone.borrow();
                                        if let Some(webview) = &borrowed.webview {
                                            webview.load_html(&content, None);
                                        }
                                    }
                                    // Update content cache in a separate borrow
                                    state_clone.borrow_mut().current_content = Some(content);

                                    // Update status to show success
                                    {
                                        let borrowed = state_clone.borrow();
                                        if let Some(status_label) = &borrowed.status_label {
                                            status_label.set_text("✅ Reloaded successfully");
                                        }
                                    }

                                    // Reset status after 2 seconds
                                    let state_for_reset = state_clone.clone();
                                    glib::timeout_add_local_once(Duration::from_secs(2), move || {
                                        let borrowed = state_for_reset.borrow();
                                        if let Some(status_label) = &borrowed.status_label {
                                            status_label.set_text("👁️ Watching for changes...");
                                        }
                                    });
                                }
                                Err(e) => {
                                    eprintln!("Failed to reload file: {}", e);
                                    // Update status to show error
                                    {
                                        let borrowed = state_clone.borrow();
                                        if let Some(status_label) = &borrowed.status_label {
                                            status_label.set_text(&format!("❌ Error: {}", e));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                glib::ControlFlow::Continue
            });

            println!("👁️ File watching enabled for: {}", file_path);

            // Update status label to indicate watching is active
            if let Some(status_label) = &state.borrow().status_label {
                status_label.set_text("👁️ Watching for changes...");
            }
        }

        Ok(())
    }
}