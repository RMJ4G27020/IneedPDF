use crate::state::AppState;
use fluent_bundle::FluentArgs;

pub enum SearchAction {
    QueryChanged(String),
    Close,
    None,
}

/// Dibuja la barra de búsqueda. Devuelve la acción si el usuario interactuó.
pub fn draw_search_bar(ui: &mut egui::Ui, state: &AppState) -> SearchAction {
    let mut action = SearchAction::None;
    let t = &state.translator;

    ui.horizontal(|ui| {
        ui.label("🔍");

        let mut query = state.search_query.clone();
        let response = ui.add(
            egui::TextEdit::singleline(&mut query)
                .hint_text(t.get("search-placeholder"))
                .desired_width(200.0),
        );

        if response.changed() {
            action = SearchAction::QueryChanged(query);
        }

        // Mostrar count de resultados
        if !state.search_query.is_empty() {
            if state.search_result_count == 0 {
                ui.label(
                    egui::RichText::new(t.get("search-no-results")).color(egui::Color32::RED),
                );
            } else {
                let mut count_args = FluentArgs::new();
                count_args.set("count", state.search_result_count as u64);
                ui.label(
                    egui::RichText::new(t.get_with_args("search-results", Some(&count_args)))
                        .color(egui::Color32::GREEN),
                );
            }
        }

        if ui.button(t.get("search-close")).clicked() {
            action = SearchAction::Close;
        }
    });

    action
}
