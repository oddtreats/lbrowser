use crate::config::Config;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command};
use tempfile::NamedTempFile;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppletInfo {
    pub code: String,
    pub codebase: Option<String>,
    pub archive: Option<String>,
    pub width: u32,
    pub height: u32,
    pub params: Vec<(String, String)>,
    pub page_url: String,
}

pub struct AppletLauncher {
    config: Config,
    running_applets: Vec<Child>,
}

impl AppletLauncher {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            running_applets: Vec::new(),
        }
    }

    pub fn launch_applet(&mut self, applet: &AppletInfo) -> Result<(), String> {
        let appletviewer = self
            .config
            .find_appletviewer()
            .ok_or_else(|| "appletviewer not found. Please install Java 8 JDK.".to_string())?;

        let html_file = self.create_applet_html(applet)?;
        let html_path = html_file.path().to_string_lossy().to_string();

        let mut cmd = Command::new(&appletviewer);

        if self.config.full_trust {
            if let Ok(policy_path) = AppletLauncher::create_security_policy() {
                cmd.arg(format!("-J-Djava.security.policy={}", policy_path.display()));
            }
        }

        cmd.arg(&html_path);

        let child = cmd
            .spawn()
            .map_err(|e| format!("Failed to launch appletviewer: {}", e))?;

        self.running_applets.push(child);

        // Keep the temp file alive by leaking it (it will be cleaned up when process exits)
        std::mem::forget(html_file);

        Ok(())
    }

    fn create_applet_html(&self, applet: &AppletInfo) -> Result<NamedTempFile, String> {
        let mut file = NamedTempFile::with_suffix(".html")
            .map_err(|e| format!("Failed to create temp file: {}", e))?;

        let codebase = applet.codebase.as_deref().unwrap_or(&applet.page_url);
        let archive = applet
            .archive
            .as_ref()
            .map(|a| format!("archive=\"{}\"", a))
            .unwrap_or_default();

        let params: String = applet
            .params
            .iter()
            .map(|(name, value)| format!("    <param name=\"{}\" value=\"{}\">\n", name, value))
            .collect();

        let html = format!(
            r#"<!DOCTYPE html>
<html>
<head>
    <title>LBrowser Applet</title>
</head>
<body>
<applet
    code="{}"
    codebase="{}"
    {}
    width="{}"
    height="{}">
{}
</applet>
</body>
</html>"#,
            applet.code, codebase, archive, applet.width, applet.height, params
        );

        file.write_all(html.as_bytes())
            .map_err(|e| format!("Failed to write applet HTML: {}", e))?;

        Ok(file)
    }

    pub fn stop_all(&mut self) {
        for mut child in self.running_applets.drain(..) {
            let _ = child.kill();
        }
    }

    pub fn create_security_policy() -> Result<PathBuf, String> {
        let policy_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("lbrowser");

        std::fs::create_dir_all(&policy_dir)
            .map_err(|e| format!("Failed to create config dir: {}", e))?;

        let policy_path = policy_dir.join("all_permissions.policy");

        let policy_content = r#"grant {
    permission java.security.AllPermission;
};
"#;

        std::fs::write(&policy_path, policy_content)
            .map_err(|e| format!("Failed to write policy file: {}", e))?;

        Ok(policy_path)
    }
}

impl Drop for AppletLauncher {
    fn drop(&mut self) {
        self.stop_all();
    }
}
