use crate::state::AppState;

pub fn draw_viewer(ui: &mut egui::Ui, state: &AppState) {
    let Some(doc_idx) = state.active_doc else {
        ui.centered_and_justified(|ui| {
            ui.label("Abre un PDF con el botón 📂 Abrir");
        });
        return;
    };

    let cache_key = (doc_idx, state.documents[doc_idx].current_page);

    if let Some(texture) = state.texture_cache.get(&cache_key) {
        let available = ui.available_size();
        let img_size = texture.size_vec2();
        let scale = (available.x / img_size.x)
            .min(available.y / img_size.y)
            .min(1.0);
        let display_size = img_size * scale;

        ui.centered_and_justified(|ui| {
            ui.image((texture.id(), display_size));
        });
    } else {
        ui.centered_and_justified(|ui| {
            ui.spinner();
            ui.label("Renderizando...");
        });
    }
}
