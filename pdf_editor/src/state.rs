use std::path::PathBuf;

pub struct OpenDocument {
    pub path: PathBuf,
    pub page_count: u16,
    pub current_page: u16,
}

pub struct AppState {
    pub documents: Vec<OpenDocument>,
    pub active_doc: Option<usize>,
    pub zoom: f32,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            documents: Vec::new(),
            active_doc: None,
            zoom: 1.0,
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
