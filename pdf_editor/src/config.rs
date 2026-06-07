use crate::i18n::Language;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppConfig {
    pub recent_files: Vec<PathBuf>,
    pub default_zoom: f32,
    pub theme_dark: bool,
    #[serde(default = "default_lang_es")]
    pub default_lang: Language,
}

fn default_lang_es() -> Language { Language::EsEs }

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            recent_files: Vec::new(),
            default_zoom: 1.0,
            theme_dark: true,
            default_lang: Language::EsEs,
        }
    }
}

impl AppConfig {
    pub fn load() -> Self {
        let path = config_path();
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = config_path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).ok();
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            std::fs::write(path, json).ok();
        }
    }

    pub fn add_recent(&mut self, path: impl AsRef<Path>) {
        let path = path.as_ref().to_path_buf();
        self.recent_files.retain(|p| p != &path);
        self.recent_files.insert(0, path);
        self.recent_files.truncate(10);
    }
}

fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("pdf_editor")
        .join("config.json")
}
