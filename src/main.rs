mod applet_launcher;
mod browser;
mod config;
mod java_detector;
mod jnlp_handler;

use browser::Browser;
use config::Config;
use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Box as GtkBox, Button, Entry, MessageDialog, MessageType, ButtonsType, DialogFlags, Orientation};
use std::cell::RefCell;
use std::rc::Rc;
use webkit2gtk::{WebContext, WebContextExt, WebView, WebViewExt as WkWebViewExt, SettingsExt as WkSettingsExt, TLSErrorsPolicy, URISchemeRequestExt};

fn main() {
    let app = Application::builder()
        .application_id("com.lbrowser.app")
        .build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let config = Config::load();
    let browser = Rc::new(RefCell::new(Browser::new(config.clone())));

    // Create main window
    let window = ApplicationWindow::builder()
        .application(app)
        .title("LBrowser - Legacy Java Browser")
        .default_width(1200)
        .default_height(800)
        .build();

    // Main vertical box
    let vbox = GtkBox::new(Orientation::Vertical, 0);

    // Toolbar
    let toolbar = GtkBox::new(Orientation::Horizontal, 5);
    toolbar.set_margin_start(5);
    toolbar.set_margin_end(5);
    toolbar.set_margin_top(5);
    toolbar.set_margin_bottom(5);

    // Navigation buttons
    let back_btn = Button::with_label("←");
    let forward_btn = Button::with_label("→");
    let refresh_btn = Button::with_label("↻");
    let home_btn = Button::with_label("⌂");

    // URL entry
    let url_entry = Entry::new();
    url_entry.set_hexpand(true);
    url_entry.set_placeholder_text(Some("Enter URL or IP address..."));

    // Go button
    let go_btn = Button::with_label("Go");

    // Java run button
    let java_btn = Button::with_label("☕ Run Java");
    java_btn.set_sensitive(false);

    // GTK3 uses pack_start instead of append
    toolbar.pack_start(&back_btn, false, false, 0);
    toolbar.pack_start(&forward_btn, false, false, 0);
    toolbar.pack_start(&refresh_btn, false, false, 0);
    toolbar.pack_start(&home_btn, false, false, 0);
    toolbar.pack_start(&url_entry, true, true, 0);
    toolbar.pack_start(&go_btn, false, false, 0);
    toolbar.pack_start(&java_btn, false, false, 0);

    // Create WebView with WebContext
    let context = WebContext::default().unwrap();

    // Ignore TLS certificate errors for legacy systems
    context.set_tls_errors_policy(TLSErrorsPolicy::Ignore);

    let webview = WebView::with_context(&context);
    webview.set_vexpand(true);
    webview.set_hexpand(true);

    // Configure settings for legacy compatibility
    if let Some(settings) = WkWebViewExt::settings(&webview) {
        settings.set_enable_javascript(true);
        settings.set_javascript_can_open_windows_automatically(true);
        settings.set_user_agent(Some(&config.user_agent));
    }

    // Load home page
    webview.load_uri(&config.home_page);

    vbox.pack_start(&toolbar, false, false, 0);
    vbox.pack_start(&webview, true, true, 0);
    window.add(&vbox);

    // Connect signals
    let webview_clone = webview.clone();
    back_btn.connect_clicked(move |_| {
        webview_clone.go_back();
    });

    let webview_clone = webview.clone();
    forward_btn.connect_clicked(move |_| {
        webview_clone.go_forward();
    });

    let webview_clone = webview.clone();
    refresh_btn.connect_clicked(move |_| {
        webview_clone.reload();
    });

    let webview_clone = webview.clone();
    let home_url = config.home_page.clone();
    home_btn.connect_clicked(move |_| {
        webview_clone.load_uri(&home_url);
    });

    // URL entry + Go button
    let webview_clone = webview.clone();
    let url_entry_clone = url_entry.clone();
    go_btn.connect_clicked(move |_| {
        let url = url_entry_clone.text().to_string();
        let normalized = normalize_url(&url);
        webview_clone.load_uri(&normalized);
    });

    let webview_clone = webview.clone();
    url_entry.connect_activate(move |entry| {
        let url = entry.text().to_string();
        let normalized = normalize_url(&url);
        webview_clone.load_uri(&normalized);
    });

    // Update URL bar when page loads
    let url_entry_clone = url_entry.clone();
    webview.connect_uri_notify(move |wv| {
        if let Some(uri) = wv.uri() {
            url_entry_clone.set_text(&uri);
        }
    });

    // Update title
    let window_clone = window.clone();
    webview.connect_title_notify(move |wv| {
        if let Some(title) = wv.title() {
            window_clone.set_title(&format!("LBrowser - {}", title));
        }
    });

    // Java button handler
    let browser_clone = browser.clone();
    let window_for_err = window.clone();
    java_btn.connect_clicked(move |_| {
        let browser = browser_clone.borrow();
        if let Err(e) = browser.launch_applet(0) {
            eprintln!("[LBrowser] Error: {}", e);
            let dialog = MessageDialog::new(
                Some(&window_for_err),
                DialogFlags::MODAL,
                MessageType::Error,
                ButtonsType::Ok,
                &e,
            );
            dialog.run();
            dialog.close();
        }
    });

    // Inject Java detector script on page load; reset state on new navigations
    let java_btn_clone = java_btn.clone();
    let browser_for_load = browser.clone();
    webview.connect_load_changed(move |wv, event| {
        use webkit2gtk::LoadEvent;
        match event {
            LoadEvent::Started => {
                java_btn_clone.set_sensitive(false);
                if let Ok(mut state) = browser_for_load.borrow().state.lock() {
                    state.detected_applets.clear();
                    state.detected_jnlp_links.clear();
                }
            }
            LoadEvent::Finished => {
                let script = browser::Browser::get_detector_script();
                wv.run_javascript(script, None::<&gtk::gio::Cancellable>, |_| {});
            }
            _ => {}
        }
    });

    // Handle IPC messages from detector.js via custom URI scheme
    let browser_for_scheme = browser.clone();
    let java_btn_for_scheme = java_btn.clone();
    context.register_uri_scheme("lbrowser", move |request| {
        let uri = request.uri().unwrap_or_default().to_string();
        let encoded = uri.trim_start_matches("lbrowser://");
        let decoded = percent_decode(encoded);

        {
            let b = browser_for_scheme.borrow();
            b.handle_ipc_message(&decoded);
            let has_applets = b.state.lock()
                .map(|s| !s.detected_applets.is_empty())
                .unwrap_or(false);
            drop(b);
            if has_applets {
                java_btn_for_scheme.set_sensitive(true);
            }
        }

        let stream = gtk::gio::MemoryInputStream::new();
        request.finish(&stream, 0, Some("text/html"));
    });

    window.show_all();
}

fn normalize_url(input: &str) -> String {
    let trimmed = input.trim();

    if trimmed.is_empty() {
        return "about:blank".to_string();
    }

    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }

    if trimmed.starts_with("file://") {
        return trimmed.to_string();
    }

    // Check if it's an IP address or domain
    if trimmed.contains('.') || trimmed.contains(':') {
        if !trimmed.contains(' ') {
            return format!("http://{}", trimmed);
        }
    }

    // Treat as search query
    format!("https://www.google.com/search?q={}", urlencoding(trimmed))
}

fn percent_decode(s: &str) -> String {
    let mut bytes = Vec::new();
    let mut iter = s.bytes();
    while let Some(b) = iter.next() {
        if b == b'%' {
            let h1 = iter.next().and_then(|b| (b as char).to_digit(16));
            let h2 = iter.next().and_then(|b| (b as char).to_digit(16));
            if let (Some(h1), Some(h2)) = (h1, h2) {
                bytes.push(((h1 << 4) | h2) as u8);
            }
        } else if b == b'+' {
            bytes.push(b' ');
        } else {
            bytes.push(b);
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn urlencoding(input: &str) -> String {
    let mut encoded = String::new();
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => {
                encoded.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    encoded
}
