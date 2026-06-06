use crate::state::AppState;

pub fn draw_viewer(ui: &mut egui::Ui, state: &AppState) {
    let Some(doc_idx) = state.active_doc else {
        ui.centered_and_justified(|ui| {
            ui.label("Abre un PDF con el botón 📂 Abrir");
        });
        return;
    };

    let doc = &state.documents[doc_idx];
    let cache_key = (doc_idx, doc.current_page);

    if let Some(ocr_text) = &doc.ocr_text {
        // Layout: imagen izquierda, texto OCR derecha
        ui.columns(2, |cols| {
            // Columna izquierda: página PDF
            if let Some(texture) = state.texture_cache.get(&cache_key) {
                let available = cols[0].available_size();
                let img_size = texture.size_vec2();
                let scale = (available.x / img_size.x)
                    .min(available.y / img_size.y)
                    .min(1.0);
                cols[0].centered_and_justified(|ui| {
                    ui.image((texture.id(), img_size * scale));
                });
            } else {
                cols[0].centered_and_justified(|ui| {
                    ui.spinner();
                });
            }

            // Columna derecha: texto OCR
            cols[1].vertical(|ui| {
                ui.heading(format!("📝 OCR — Pág. {}", doc.current_page + 1));
                ui.separator();
                if ocr_text.trim().is_empty() {
                    ui.label(egui::RichText::new("Sin texto detectado en esta página.").italics());
                } else {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.label(egui::RichText::new(ocr_text).monospace());
                    });
                }
            });
        });
    } else if state.ocr_running {
        // OCR en progreso — mostrar página con spinner superpuesto
        if let Some(texture) = state.texture_cache.get(&cache_key) {
            let available = ui.available_size();
            let img_size = texture.size_vec2();
            let scale = (available.x / img_size.x * 0.8)
                .min(available.y / img_size.y * 0.8)
                .min(1.0);
            ui.vertical_centered(|ui| {
                ui.image((texture.id(), img_size * scale));
                ui.add_space(8.0);
                ui.spinner();
                ui.label("Ejecutando OCR...");
            });
        } else {
            ui.centered_and_justified(|ui| {
                ui.spinner();
                ui.label("Ejecutando OCR...");
            });
        }
    } else {
        // Vista normal
        if let Some(texture) = state.texture_cache.get(&cache_key) {
            let available = ui.available_size();
            let img_size = texture.size_vec2();
            let scale = (available.x / img_size.x)
                .min(available.y / img_size.y)
                .min(1.0);
            ui.centered_and_justified(|ui| {
                ui.image((texture.id(), img_size * scale));
            });
        } else {
            ui.centered_and_justified(|ui| {
                ui.spinner();
                ui.label("Renderizando...");
            });
        }
    }
}
