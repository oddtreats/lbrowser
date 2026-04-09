use crate::config::Config;
use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::{Child, Command};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JnlpInfo {
    pub title: Option<String>,
    pub vendor: Option<String>,
    pub description: Option<String>,
    pub main_class: Option<String>,
    pub jars: Vec<String>,
    pub codebase: Option<String>,
}

pub struct JnlpHandler {
    config: Config,
    running_apps: Vec<Child>,
}

impl JnlpHandler {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            running_apps: Vec::new(),
        }
    }

    pub fn is_jnlp_url(url: &str) -> bool {
        url.to_lowercase().ends_with(".jnlp")
    }

    pub fn launch_jnlp(&mut self, jnlp_path: &Path) -> Result<(), String> {
        let javaws = self
            .config
            .find_javaws()
            .ok_or_else(|| "javaws not found. Please install IcedTea-Web or Java 8.".to_string())?;

        let mut cmd = Command::new(&javaws);

        if self.config.full_trust {
            cmd.arg("-nosecurity");
        }

        cmd.arg(jnlp_path);

        let child = cmd
            .spawn()
            .map_err(|e| format!("Failed to launch javaws: {}", e))?;

        self.running_apps.push(child);

        Ok(())
    }

    pub fn launch_jnlp_url(&mut self, url: &str) -> Result<(), String> {
        let javaws = self
            .config
            .find_javaws()
            .ok_or_else(|| "javaws not found. Please install IcedTea-Web or Java 8.".to_string())?;

        let mut cmd = Command::new(&javaws);

        if self.config.full_trust {
            cmd.arg("-nosecurity");
        }

        cmd.arg(url);

        let child = cmd
            .spawn()
            .map_err(|e| format!("Failed to launch javaws: {}", e))?;

        self.running_apps.push(child);

        Ok(())
    }

    pub fn parse_jnlp(content: &str) -> Result<JnlpInfo, String> {
        let mut reader = Reader::from_str(content);
        reader.config_mut().trim_text(true);

        let mut info = JnlpInfo::default();
        let mut in_information = false;
        let mut current_tag = String::new();

        loop {
            match reader.read_event() {
                Ok(Event::Start(ref e)) => {
                    let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    current_tag = name.clone();

                    match name.as_str() {
                        "jnlp" => {
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"codebase" {
                                    info.codebase = Some(
                                        String::from_utf8_lossy(&attr.value).to_string(),
                                    );
                                }
                            }
                        }
                        "information" => {
                            in_information = true;
                        }
                        "jar" => {
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"href" {
                                    info.jars.push(
                                        String::from_utf8_lossy(&attr.value).to_string(),
                                    );
                                }
                            }
                        }
                        "application-desc" => {
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"main-class" {
                                    info.main_class = Some(
                                        String::from_utf8_lossy(&attr.value).to_string(),
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Ok(Event::End(ref e)) => {
                    let name_bytes = e.name();
                    let name = String::from_utf8_lossy(name_bytes.as_ref());
                    if name == "information" {
                        in_information = false;
                    }
                }
                Ok(Event::Text(e)) => {
                    if in_information {
                        let text = e.unescape().unwrap_or_default().to_string();
                        match current_tag.as_str() {
                            "title" => info.title = Some(text),
                            "vendor" => info.vendor = Some(text),
                            "description" => info.description = Some(text),
                            _ => {}
                        }
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(format!("Error parsing JNLP: {}", e)),
                _ => {}
            }
        }

        Ok(info)
    }

    pub fn stop_all(&mut self) {
        for mut child in self.running_apps.drain(..) {
            let _ = child.kill();
        }
    }
}

impl Drop for JnlpHandler {
    fn drop(&mut self) {
        self.stop_all();
    }
}
