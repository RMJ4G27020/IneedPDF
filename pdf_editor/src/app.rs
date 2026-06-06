use crate::{
    config::AppConfig,
    state::AppState,
};
use eframe::egui;

pub struct PdfEditorApp {
    pub state: AppState,
    pub config: AppConfig,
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
}

impl eframe::App for PdfEditorApp {
    fn update(&mut self, _ctx: &egui::Context, _frame: &mut eframe::Frame) {}
}
