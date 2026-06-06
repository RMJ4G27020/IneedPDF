use crate::pdf::worker::{RenderRequest, RenderResult, RenderWorker};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct OpenDocument {
    pub path: PathBuf,
    pub page_count: u16,
    pub current_page: u16,
    pub ocr_text: Option<String>,
}

pub struct AppState {
    pub documents: Vec<OpenDocument>,
    pub active_doc: Option<usize>,
    pub zoom: f32,
    pub worker: RenderWorker,
    pub texture_cache: HashMap<(usize, u16), egui::TextureHandle>,
    pub pending_request: Option<u64>,
    pub ocr_running: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            documents: Vec::new(),
            active_doc: None,
            zoom: 1.0,
            worker: RenderWorker::spawn(),
            texture_cache: HashMap::new(),
            pending_request: None,
            ocr_running: false,
        }
    }

    pub fn open_document(&mut self, path: PathBuf, page_count: u16) -> usize {
        self.documents.push(OpenDocument {
            path,
            page_count,
            current_page: 0,
            ocr_text: None,
        });
        let idx = self.documents.len() - 1;
        self.active_doc = Some(idx);
        idx
    }

    pub fn request_render(&mut self, doc_idx: usize) {
        let Some(doc) = self.documents.get(doc_idx) else {
            return;
        };
        let request_id = REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        self.pending_request = Some(request_id);
        self.worker
            .send(RenderRequest {
                path: doc.path.to_string_lossy().to_string(),
                page_index: doc.current_page,
                zoom: self.zoom,
                request_id,
            })
            .ok();
    }

    pub fn poll_render_result(&mut self) -> Option<RenderResult> {
        self.worker.receiver().try_recv().ok()
    }

    pub fn navigate_to(&mut self, doc_idx: usize, page: u16) {
        if let Some(doc) = self.documents.get_mut(doc_idx) {
            doc.current_page = page.min(doc.page_count.saturating_sub(1));
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
