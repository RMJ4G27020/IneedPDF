use crate::{
    config::AppConfig,
    pdf::document::PdfFile,
    state::AppState,
    ui::{
        sidebar::draw_sidebar,
        toolbar::{draw_toolbar, ToolbarAction},
        viewer::draw_viewer,
    },
};
use eframe::egui;

pub struct PdfEditorApp {
    state: AppState,
    config: AppConfig,
}

impl PdfEditorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load();
        if config.theme_dark {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
        } else {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
        }
        Self {
            state: AppState::new(),
            config,
        }
    }

    fn handle_open_file(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PDF", &["pdf"])
            .pick_file()
        {
            match PdfFile::open(&path) {
                Ok(doc) => {
                    let page_count = doc.page_count();
                    let doc_idx = self.state.open_document(path.clone(), page_count);
                    self.config.add_recent(&path);
                    self.config.save();
                    self.state.request_render(doc_idx);
                    ctx.request_repaint();
                }
                Err(e) => {
                    log::error!("Error al abrir {}: {e}", path.display());
                }
            }
        }
    }

    fn upload_texture_if_ready(&mut self, ctx: &egui::Context) {
        while let Some(result) = self.state.poll_render_result() {
            if Some(result.request_id) != self.state.pending_request {
                continue;
            }
            if let (Some(doc_idx), Ok(bitmap)) = (self.state.active_doc, result.bitmap) {
                let page = self.state.documents[doc_idx].current_page;
                let color_image = egui::ColorImage::from_rgba_unmultiplied(
                    [bitmap.width as usize, bitmap.height as usize],
                    &bitmap.data,
                );
                let texture = ctx.load_texture(
                    format!("page-{doc_idx}-{page}"),
                    color_image,
                    egui::TextureOptions::LINEAR,
                );
                self.state.texture_cache.insert((doc_idx, page), texture);
                self.state.pending_request = None;
            }
        }
    }
}

impl eframe::App for PdfEditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.upload_texture_if_ready(ctx);

        let toolbar_action = egui::TopBottomPanel::top("toolbar")
            .show(ctx, |ui| draw_toolbar(ui, &self.state))
            .inner;

        let sidebar_page = egui::SidePanel::left("sidebar")
            .min_width(120.0)
            .show(ctx, |ui| draw_sidebar(ui, &self.state))
            .inner;

        egui::CentralPanel::default().show(ctx, |ui| draw_viewer(ui, &self.state));

        let doc_idx = self.state.active_doc;

        if let Some(page) = sidebar_page {
            if let Some(idx) = doc_idx {
                self.state.navigate_to(idx, page);
                self.state.request_render(idx);
                ctx.request_repaint();
            }
        }

        match toolbar_action {
            ToolbarAction::OpenFile => self.handle_open_file(ctx),
            ToolbarAction::ZoomIn => {
                self.state.zoom = (self.state.zoom + 0.25).min(4.0);
                if let Some(idx) = doc_idx {
                    self.state.texture_cache.clear();
                    self.state.request_render(idx);
                }
            }
            ToolbarAction::ZoomOut => {
                self.state.zoom = (self.state.zoom - 0.25).max(0.25);
                if let Some(idx) = doc_idx {
                    self.state.texture_cache.clear();
                    self.state.request_render(idx);
                }
            }
            ToolbarAction::ZoomReset => {
                self.state.zoom = 1.0;
                if let Some(idx) = doc_idx {
                    self.state.texture_cache.clear();
                    self.state.request_render(idx);
                }
            }
            ToolbarAction::PrevPage => {
                if let Some(idx) = doc_idx {
                    let current = self.state.documents[idx].current_page;
                    if current > 0 {
                        self.state.navigate_to(idx, current - 1);
                        self.state.request_render(idx);
                        ctx.request_repaint();
                    }
                }
            }
            ToolbarAction::NextPage => {
                if let Some(idx) = doc_idx {
                    let current = self.state.documents[idx].current_page;
                    self.state.navigate_to(idx, current + 1);
                    self.state.request_render(idx);
                    ctx.request_repaint();
                }
            }
            ToolbarAction::RunOcr => {
                // Placeholder — implementación completa en Task 3
                if let Some(idx) = doc_idx {
                    log::info!("OCR solicitado para documento {idx}");
                    self.state.ocr_running = true;
                    // El hilo OCR real se implementa en Task 3
                    self.state.ocr_running = false; // reset inmediato por ahora
                }
            }
            ToolbarAction::None => {}
        }

        if self.state.pending_request.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }
}
