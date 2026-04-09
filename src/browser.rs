use crate::applet_launcher::AppletLauncher;
use crate::config::Config;
use crate::java_detector::{parse_ipc_message, DetectedApplet, JavaDetectionResult, JnlpLink, DETECTOR_JS};
use crate::jnlp_handler::JnlpHandler;
use std::sync::{Arc, Mutex};

pub struct BrowserState {
    pub current_url: String,
    pub title: String,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub detected_applets: Vec<DetectedApplet>,
    pub detected_jnlp_links: Vec<JnlpLink>,
}

impl Default for BrowserState {
    fn default() -> Self {
        Self {
            current_url: String::new(),
            title: "LBrowser".to_string(),
            can_go_back: false,
            can_go_forward: false,
            detected_applets: Vec::new(),
            detected_jnlp_links: Vec::new(),
        }
    }
}

pub struct Browser {
    pub config: Config,
    pub state: Arc<Mutex<BrowserState>>,
    pub applet_launcher: Arc<Mutex<AppletLauncher>>,
    pub jnlp_handler: Arc<Mutex<JnlpHandler>>,
}

impl Browser {
    pub fn new(config: Config) -> Self {
        let applet_launcher = AppletLauncher::new(config.clone());
        let jnlp_handler = JnlpHandler::new(config.clone());

        Self {
            config,
            state: Arc::new(Mutex::new(BrowserState::default())),
            applet_launcher: Arc::new(Mutex::new(applet_launcher)),
            jnlp_handler: Arc::new(Mutex::new(jnlp_handler)),
        }
    }

    pub fn handle_ipc_message(&self, message: &str) {
        if let Some(ipc_msg) = parse_ipc_message(message) {
            match ipc_msg.msg_type.as_str() {
                "java_detected" => {
                    if let Some(result) = ipc_msg.data {
                        self.on_java_detected(result);
                    }
                }
                _ => {}
            }
        }
    }

    fn on_java_detected(&self, result: JavaDetectionResult) {
        let mut state = self.state.lock().unwrap();
        state.detected_applets = result.applets.clone();
        state.detected_jnlp_links = result.jnlp_links.clone();
        if !result.page_url.is_empty() {
            state.current_url = result.page_url.clone();
        }

        let applet_count = result.applets.len();
        let jnlp_count = result.jnlp_links.len();

        if applet_count > 0 || jnlp_count > 0 {
            println!(
                "[LBrowser] Detected {} applet(s) and {} JNLP link(s) on {}",
                applet_count, jnlp_count, result.page_url
            );
        }
    }

    pub fn launch_applet(&self, index: usize) -> Result<(), String> {
        let state = self.state.lock().unwrap();
        let applet = state
            .detected_applets
            .get(index)
            .ok_or_else(|| "Applet not found".to_string())?;

        let applet_info = applet.to_applet_info(&state.current_url);
        drop(state);

        let mut launcher = self.applet_launcher.lock().unwrap();
        launcher.launch_applet(&applet_info)
    }

    pub fn launch_jnlp(&self, url: &str) -> Result<(), String> {
        let mut handler = self.jnlp_handler.lock().unwrap();
        handler.launch_jnlp_url(url)
    }

    pub fn get_detector_script() -> &'static str {
        DETECTOR_JS
    }

    pub fn normalize_url(input: &str) -> String {
        let trimmed = input.trim();

        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            return trimmed.to_string();
        }

        if trimmed.starts_with("file://") {
            return trimmed.to_string();
        }

        // Check if it looks like a domain
        if trimmed.contains('.') && !trimmed.contains(' ') {
            return format!("https://{}", trimmed);
        }

        // Treat as search query
        format!(
            "https://www.google.com/search?q={}",
            urlencoding::encode(trimmed)
        )
    }
}

mod urlencoding {
    pub fn encode(input: &str) -> String {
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
}
