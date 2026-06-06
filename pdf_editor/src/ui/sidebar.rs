use crate::state::AppState;

/// Devuelve Some(page_index) si el usuario hizo click en una página del sidebar.
pub fn draw_sidebar(ui: &mut egui::Ui, state: &AppState) -> Option<u16> {
    let Some(doc_idx) = state.active_doc else {
        return None;
    };
    let Some(doc) = state.documents.get(doc_idx) else {
        return None;
    };

    let mut go_to = None;

    egui::ScrollArea::vertical().show(ui, |ui| {
        for page in 0..doc.page_count {
            let is_current = page == doc.current_page;
            let label = format!("Pág. {}", page + 1);
            if ui.selectable_label(is_current, &label).clicked() {
                go_to = Some(page);
            }
        }
    });

    go_to
}
