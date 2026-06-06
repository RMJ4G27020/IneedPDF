use crate::state::AppState;

pub enum ToolbarAction {
    OpenFile,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    PrevPage,
    NextPage,
    RunOcr,
    None,
}

pub fn draw_toolbar(ui: &mut egui::Ui, state: &AppState) -> ToolbarAction {
    let mut action = ToolbarAction::None;

    egui::menu::bar(ui, |ui| {
        if ui.button("📂 Abrir").clicked() {
            action = ToolbarAction::OpenFile;
        }

        ui.separator();

        if ui.button("🔍−").clicked() {
            action = ToolbarAction::ZoomOut;
        }
        ui.label(format!("{:.0}%", state.zoom * 100.0));
        if ui.button("🔍+").clicked() {
            action = ToolbarAction::ZoomIn;
        }
        if ui.button("1:1").clicked() {
            action = ToolbarAction::ZoomReset;
        }

        ui.separator();

        if ui.button("◀").clicked() {
            action = ToolbarAction::PrevPage;
        }

        if let Some(doc_idx) = state.active_doc {
            if let Some(doc) = state.documents.get(doc_idx) {
                ui.label(format!(
                    "Página {} / {}",
                    doc.current_page + 1,
                    doc.page_count
                ));
            }
        }

        if ui.button("▶").clicked() {
            action = ToolbarAction::NextPage;
        }

        ui.separator();
        let ocr_label = if state.ocr_running { "⏳ OCR..." } else { "📝 OCR" };
        if ui
            .add_enabled(!state.ocr_running, egui::Button::new(ocr_label))
            .clicked()
        {
            action = ToolbarAction::RunOcr;
        }
    });

    action
}
