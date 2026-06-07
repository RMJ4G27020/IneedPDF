use crate::state::AppState;

pub enum TabAction {
    SwitchTo(usize),
    Close(usize),
    None,
}

/// Dibuja la barra de pestañas. Devuelve la acción si el usuario interactuó.
pub fn draw_tabs(ui: &mut egui::Ui, state: &AppState) -> TabAction {
    let mut action = TabAction::None;

    if state.documents.is_empty() {
        return action;
    }

    ui.horizontal(|ui| {
        for (idx, doc) in state.documents.iter().enumerate() {
            let is_active = state.active_doc == Some(idx);
            let name = doc
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| format!("Doc {}", idx + 1));

            let tab_text = egui::RichText::new(&name);
            let tab_text = if is_active {
                tab_text.strong()
            } else {
                tab_text
            };

            let response = ui.selectable_label(is_active, tab_text);
            if response.clicked() && !is_active {
                action = TabAction::SwitchTo(idx);
            }

            // Botón de cierre × en cada pestaña
            let close_btn = ui.small_button("×");
            if close_btn.clicked() {
                action = TabAction::Close(idx);
            }

            ui.separator();
        }
    });

    action
}
