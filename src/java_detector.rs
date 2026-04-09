use crate::applet_launcher::AppletInfo;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const DETECTOR_JS: &str = include_str!("../assets/detector.js");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedApplet {
    pub id: String,
    #[serde(rename = "type")]
    pub applet_type: String,
    pub code: String,
    pub codebase: String,
    pub archive: String,
    pub width: u32,
    pub height: u32,
    pub params: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JnlpLink {
    pub href: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaDetectionResult {
    pub applets: Vec<DetectedApplet>,
    #[serde(rename = "jnlpLinks")]
    pub jnlp_links: Vec<JnlpLink>,
    #[serde(rename = "pageUrl")]
    pub page_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcMessage {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub data: Option<JavaDetectionResult>,
}

impl DetectedApplet {
    pub fn to_applet_info(&self, page_url: &str) -> AppletInfo {
        let params: Vec<(String, String)> = self
            .params
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();

        AppletInfo {
            code: self.code.clone(),
            codebase: if self.codebase.is_empty() {
                None
            } else {
                Some(self.codebase.clone())
            },
            archive: if self.archive.is_empty() {
                None
            } else {
                Some(self.archive.clone())
            },
            width: self.width,
            height: self.height,
            params,
            page_url: page_url.to_string(),
        }
    }
}

pub fn parse_ipc_message(message: &str) -> Option<IpcMessage> {
    serde_json::from_str(message).ok()
}
