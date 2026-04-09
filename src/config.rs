use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub java_home: Option<PathBuf>,
    pub home_page: String,
    pub user_agent: String,
    pub full_trust: bool,
    pub bookmarks: Vec<Bookmark>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub name: String,
    pub url: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            java_home: None,
            home_page: "https://www.google.com".to_string(),
            user_agent: "Mozilla/5.0 (Windows NT 6.1; WOW64; rv:52.0) Gecko/20100101 Firefox/52.0".to_string(),
            full_trust: true,
            bookmarks: vec![
                Bookmark {
                    name: "Java Test Applets".to_string(),
                    url: "https://www.javatester.org/".to_string(),
                },
            ],
        }
    }
}

impl Config {
    pub fn load() -> Self {
        let config_path = Self::config_path();
        if config_path.exists() {
            if let Ok(contents) = std::fs::read_to_string(&config_path) {
                if let Ok(config) = toml::from_str(&contents) {
                    return config;
                }
            }
        }
        let config = Config::default();
        let _ = config.save();
        config
    }

    pub fn save(&self) -> std::io::Result<()> {
        let config_path = Self::config_path();
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let contents = toml::to_string_pretty(self).unwrap_or_default();
        std::fs::write(config_path, contents)
    }

    fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("lbrowser")
            .join("config.toml")
    }

    pub fn find_java(&self) -> Option<PathBuf> {
        if let Some(ref java_home) = self.java_home {
            let java_bin = java_home.join("bin").join("java");
            if java_bin.exists() {
                return Some(java_bin);
            }
        }

        if let Ok(java_home) = std::env::var("JAVA_HOME") {
            let java_bin = PathBuf::from(&java_home).join("bin").join("java");
            if java_bin.exists() {
                return Some(java_bin);
            }
        }

        which::which("java").ok()
    }

    pub fn find_appletviewer(&self) -> Option<PathBuf> {
        if let Some(ref java_home) = self.java_home {
            let appletviewer = java_home.join("bin").join("appletviewer");
            if appletviewer.exists() {
                return Some(appletviewer);
            }
        }

        if let Ok(java_home) = std::env::var("JAVA_HOME") {
            let appletviewer = PathBuf::from(&java_home).join("bin").join("appletviewer");
            if appletviewer.exists() {
                return Some(appletviewer);
            }
        }

        which::which("appletviewer").ok()
    }

    pub fn find_javaws(&self) -> Option<PathBuf> {
        if let Some(ref java_home) = self.java_home {
            let javaws = java_home.join("bin").join("javaws");
            if javaws.exists() {
                return Some(javaws);
            }
        }

        if let Ok(java_home) = std::env::var("JAVA_HOME") {
            let javaws = PathBuf::from(&java_home).join("bin").join("javaws");
            if javaws.exists() {
                return Some(javaws);
            }
        }

        which::which("javaws").ok()
    }
}
