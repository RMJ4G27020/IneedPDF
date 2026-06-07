use crate::annotation::model::AnnotationStore;
use crate::i18n::{Language, Translator};
use crate::pdf::worker::{RenderRequest, RenderResult, RenderWorker};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};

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
    pub ocr_rx: Option<Receiver<Option<String>>>,
    pub translator: Translator,
    pub search_visible: bool,
    pub search_query: String,
    pub search_result_count: usize,
    pub annotations: AnnotationStore,
    pub annotation_mode: bool,
    pub is_fullscreen: bool,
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
            ocr_rx: None,
            translator: Translator::new(Language::EsEs),
            search_visible: false,
            search_query: String::new(),
            search_result_count: 0,
            annotations: AnnotationStore::new(),
            annotation_mode: false,
            is_fullscreen: false,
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

    pub fn start_ocr(&mut self, path: String, page: u16, zoom: f32) {
        let (tx, rx) = mpsc::channel();
        self.ocr_rx = Some(rx);
        self.ocr_running = true;

        std::thread::spawn(move || {
            use crate::ocr::engine::OcrEngine;
            use crate::pdf::{document::PdfFile, renderer::PageRenderer};

            let result: Option<String> = (|| {
                let doc = PdfFile::open(&path).ok()?;
                let renderer = PageRenderer::new();
                let bitmap = renderer.render_page(&doc, page, zoom).ok()?;

                let img = image::RgbaImage::from_raw(bitmap.width, bitmap.height, bitmap.data)?;
                let mut png_bytes: Vec<u8> = Vec::new();
                image::DynamicImage::ImageRgba8(img)
                    .write_to(
                        &mut std::io::Cursor::new(&mut png_bytes),
                        image::ImageFormat::Png,
                    )
                    .ok()?;

                let engine = OcrEngine::new("eng");
                engine.ocr_image_bytes(&png_bytes).ok()
            })();

            tx.send(result).ok();
        });
    }

    pub fn poll_ocr_result(&mut self) -> Option<Option<String>> {
        let rx = self.ocr_rx.as_ref()?;
        match rx.try_recv() {
            Ok(result) => {
                self.ocr_running = false;
                self.ocr_rx = None;
                Some(result)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.ocr_running = false;
                self.ocr_rx = None;
                Some(None)
            }
        }
    }

    pub fn poll_render_result(&mut self) -> Option<RenderResult> {
        self.worker.receiver().try_recv().ok()
    }

    /// Cierra el documento en `doc_idx` y actualiza `active_doc`.
    pub fn close_document(&mut self, doc_idx: usize) {
        if doc_idx >= self.documents.len() {
            return;
        }
        // Capture before removal: OCR always runs on the active document.
        let is_active = self.active_doc == Some(doc_idx);
        self.documents.remove(doc_idx);
        // Limpiar texturas del documento cerrado y reindexar las posteriores
        let new_cache: std::collections::HashMap<(usize, u16), egui::TextureHandle> = self
            .texture_cache
            .drain()
            .filter_map(|((d, p), t)| {
                if d == doc_idx {
                    None // descartar texturas del doc cerrado
                } else {
                    let new_d = if d > doc_idx { d - 1 } else { d };
                    Some(((new_d, p), t))
                }
            })
            .collect();
        self.texture_cache = new_cache;

        self.annotations.clear_doc(doc_idx);
        self.active_doc = if self.documents.is_empty() {
            None
        } else {
            Some(doc_idx.min(self.documents.len() - 1))
        };

        // Cancelar OCR solo si se cerró el documento activo (el único que puede tener OCR en curso)
        if is_active {
            self.ocr_rx = None;
            self.ocr_running = false;
        }
    }

    /// Activa el documento en `doc_idx`.
    pub fn switch_to(&mut self, doc_idx: usize) {
        if doc_idx < self.documents.len() {
            self.active_doc = Some(doc_idx);
        }
    }

    pub fn navigate_to(&mut self, doc_idx: usize, page: u16) {
        if let Some(doc) = self.documents.get_mut(doc_idx) {
            doc.current_page = page.min(doc.page_count.saturating_sub(1));
            // Cancelar OCR pendiente para evitar que el resultado se asigne a la página incorrecta
            self.ocr_rx = None;
            self.ocr_running = false;
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
