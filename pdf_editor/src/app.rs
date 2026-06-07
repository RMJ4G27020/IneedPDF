use crate::{
    config::AppConfig,
    pdf::document::PdfFile,
    state::AppState,
    text::extractor::TextExtractor,
    ui::{
        search::{draw_search_bar, SearchAction},
        sidebar::draw_sidebar,
        tabs::{draw_tabs, TabAction},
        toolbar::{draw_toolbar, ToolbarAction},
        viewer::draw_viewer,
    },
};
use eframe::egui;

pub struct PdfEditorApp {
    state: AppState,
    config: AppConfig,
    text_extractor: TextExtractor,
}

impl PdfEditorApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = AppConfig::load();
        if config.theme_dark {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
        } else {
            cc.egui_ctx.set_visuals(egui::Visuals::light());
        }
        let mut state = AppState::new();
        state.translator.set_language(config.default_lang);
        Self { state, config, text_extractor: TextExtractor::new() }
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
    fn run_search(&mut self) {
        let Some(idx) = self.state.active_doc else { return };
        let query = self.state.search_query.clone();
        if query.is_empty() {
            self.state.search_result_count = 0;
            return;
        }
        let doc = match crate::pdf::document::PdfFile::open(&self.state.documents[idx].path) {
            Ok(d) => d,
            Err(_) => return,
        };
        let page = self.state.documents[idx].current_page;
        match self.text_extractor.search_page(&doc, page, &query) {
            Ok(results) => self.state.search_result_count = results.len(),
            Err(_) => self.state.search_result_count = 0,
        }
    }

    fn collect_ocr_if_ready(&mut self) {
        if let Some(result) = self.state.poll_ocr_result() {
            if let Some(idx) = self.state.active_doc {
                let text = result.unwrap_or_else(|| String::new());
                self.state.documents[idx].ocr_text = Some(text);
            }
        }
    }
}

impl eframe::App for PdfEditorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.upload_texture_if_ready(ctx);
        self.collect_ocr_if_ready();

        let toolbar_action = egui::TopBottomPanel::top("toolbar")
            .show(ctx, |ui| draw_toolbar(ui, &self.state))
            .inner;

        // Barra de pestañas (bajo el toolbar, sobre el sidebar+viewer)
        let tab_action = egui::TopBottomPanel::top("tabs")
            .show(ctx, |ui| draw_tabs(ui, &self.state))
            .inner;

        match tab_action {
            TabAction::SwitchTo(idx) => {
                self.state.switch_to(idx);
                self.state.request_render(idx);
                ctx.request_repaint();
            }
            TabAction::Close(idx) => {
                self.state.close_document(idx);
                if let Some(active) = self.state.active_doc {
                    self.state.request_render(active);
                }
                ctx.request_repaint();
            }
            TabAction::None => {}
        }

        let sidebar_page = egui::SidePanel::left("sidebar")
            .min_width(120.0)
            .show(ctx, |ui| draw_sidebar(ui, &self.state))
            .inner;

        // Barra de búsqueda — visible con Ctrl+F o botón toolbar
        if self.state.search_visible {
            let search_action = egui::TopBottomPanel::bottom("search_bar")
                .show(ctx, |ui| draw_search_bar(ui, &self.state))
                .inner;

            match search_action {
                SearchAction::QueryChanged(q) => {
                    self.state.search_query = q;
                    self.run_search();
                }
                SearchAction::Close => {
                    self.state.search_visible = false;
                    self.state.search_query.clear();
                    self.state.search_result_count = 0;
                }
                SearchAction::None => {}
            }
        }

        // F11 toggles fullscreen
        if ctx.input(|i| i.key_pressed(egui::Key::F11)) {
            self.state.is_fullscreen = !self.state.is_fullscreen;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.state.is_fullscreen));
        }

        // Escape exits fullscreen
        if self.state.is_fullscreen && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.state.is_fullscreen = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }

        // Ctrl+F toggles search bar
        if ctx.input(|i| i.key_pressed(egui::Key::F) && i.modifiers.ctrl) {
            self.state.search_visible = !self.state.search_visible;
            if !self.state.search_visible {
                self.state.search_query.clear();
                self.state.search_result_count = 0;
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            let image_rect = draw_viewer(ui, &self.state);

            // Capturar clicks para añadir anotaciones
            if self.state.annotation_mode {
                let (clicked, pos) = ctx.input(|i| {
                    let clicked = i.pointer.button_clicked(egui::PointerButton::Primary);
                    let pos = i.pointer.interact_pos();
                    (clicked, pos)
                });
                if clicked {
                    if let (Some(pos), Some(rect)) = (pos, image_rect) {
                        if rect.contains(pos) {
                            let nx = (pos.x - rect.min.x) / rect.width();
                            let ny = (pos.y - rect.min.y) / rect.height();
                            if let Some(idx) = self.state.active_doc {
                                let page = self.state.documents[idx].current_page;
                                self.state.annotations.add(
                                    idx,
                                    page,
                                    crate::annotation::model::Annotation::Highlight {
                                        rect: [(nx - 0.05).max(0.0), (ny - 0.01).max(0.0), 0.10, 0.02],
                                        color: [255, 255, 0, 100],
                                    },
                                );
                            }
                        }
                    }
                }
            }
        });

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
                if let Some(idx) = doc_idx {
                    let doc = &self.state.documents[idx];
                    let path = doc.path.to_string_lossy().to_string();
                    let page = doc.current_page;
                    let zoom = self.state.zoom;
                    self.state.start_ocr(path, page, zoom);
                }
            }
            ToolbarAction::SearchToggle => {
                self.state.search_visible = !self.state.search_visible;
                if !self.state.search_visible {
                    self.state.search_query.clear();
                    self.state.search_result_count = 0;
                }
            }
            ToolbarAction::AnnotationToggle => {
                self.state.annotation_mode = !self.state.annotation_mode;
            }
            ToolbarAction::FullscreenToggle => {
                self.state.is_fullscreen = !self.state.is_fullscreen;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.state.is_fullscreen));
            }
            ToolbarAction::ChangeLanguage(lang) => {
                self.state.translator.set_language(lang);
                self.config.default_lang = lang;
                self.config.save();
            }
            ToolbarAction::None => {}
        }

        if self.state.pending_request.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }

        if self.state.ocr_running {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }
}
