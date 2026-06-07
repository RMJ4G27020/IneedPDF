use crate::i18n::Language;
use crate::state::AppState;
use fluent_bundle::FluentArgs;

pub enum ToolbarAction {
    OpenFile,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    PrevPage,
    NextPage,
    RunOcr,
    SearchToggle,
    AnnotationToggle,
    FullscreenToggle,
    ChangeLanguage(Language),
    None,
}

pub fn draw_toolbar(ui: &mut egui::Ui, state: &AppState) -> ToolbarAction {
    let mut action = ToolbarAction::None;
    let t = &state.translator;

    egui::menu::bar(ui, |ui| {
        if ui.button(format!("📂 {}", t.get("toolbar-open"))).clicked() {
            action = ToolbarAction::OpenFile;
        }

        ui.separator();

        if ui.button(t.get("toolbar-zoom-out")).clicked() {
            action = ToolbarAction::ZoomOut;
        }
        ui.label(format!("{:.0}%", state.zoom * 100.0));
        if ui.button(t.get("toolbar-zoom-in")).clicked() {
            action = ToolbarAction::ZoomIn;
        }
        if ui.button(t.get("toolbar-zoom-reset")).clicked() {
            action = ToolbarAction::ZoomReset;
        }

        ui.separator();

        if ui.button(t.get("toolbar-prev-page")).clicked() {
            action = ToolbarAction::PrevPage;
        }

        if let Some(doc_idx) = state.active_doc {
            if let Some(doc) = state.documents.get(doc_idx) {
                let mut page_args = FluentArgs::new();
                page_args.set("current", (doc.current_page + 1) as u64);
                page_args.set("total", doc.page_count as u64);
                ui.label(t.get_with_args("viewer-page-of", Some(&page_args)));
            }
        }

        if ui.button(t.get("toolbar-next-page")).clicked() {
            action = ToolbarAction::NextPage;
        }

        ui.separator();
        if ui.button(format!("🔍 {}", t.get("toolbar-search"))).clicked() {
            action = ToolbarAction::SearchToggle;
        }

        ui.separator();
        let annotate_label = if state.annotation_mode {
            format!("✏️ {} ●", t.get("toolbar-annotate"))
        } else {
            format!("✏️ {}", t.get("toolbar-annotate"))
        };
        if ui.button(&annotate_label).clicked() {
            action = ToolbarAction::AnnotationToggle;
        }

        ui.separator();
        let ocr_label = if state.ocr_running {
            "⏳ OCR...".to_string()
        } else {
            format!("📝 {}", t.get("toolbar-ocr"))
        };
        if ui
            .add_enabled(!state.ocr_running, egui::Button::new(&ocr_label))
            .clicked()
        {
            action = ToolbarAction::RunOcr;
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let current = state.translator.current_language();
            egui::ComboBox::from_id_salt("lang_selector")
                .selected_text(current.display_name())
                .show_ui(ui, |ui| {
                    if ui.selectable_label(current == Language::EsEs, "Español").clicked() {
                        action = ToolbarAction::ChangeLanguage(Language::EsEs);
                    }
                    if ui.selectable_label(current == Language::EnUs, "English").clicked() {
                        action = ToolbarAction::ChangeLanguage(Language::EnUs);
                    }
                });

            // Fullscreen button (to the left of the ComboBox)
            let fs_key = if state.is_fullscreen {
                "toolbar-exit-fullscreen"
            } else {
                "toolbar-fullscreen"
            };
            if ui.button(format!("⛶ {}", t.get(fs_key))).clicked() {
                action = ToolbarAction::FullscreenToggle;
            }
        });
    });

    action
}
