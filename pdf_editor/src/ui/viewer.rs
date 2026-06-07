use crate::annotation::model::Annotation;
use crate::state::AppState;

fn draw_annotation_overlays(ui: &egui::Ui, state: &AppState, doc_idx: usize, page: u16, image_rect: egui::Rect) {
    let annotations = state.annotations.get(doc_idx, page);
    if annotations.is_empty() {
        return;
    }
    let painter = ui.painter();
    for ann in annotations {
        match ann {
            Annotation::Highlight { rect, color } => {
                let x = image_rect.min.x + rect[0] * image_rect.width();
                let y = image_rect.min.y + rect[1] * image_rect.height();
                let w = rect[2] * image_rect.width();
                let h = rect[3] * image_rect.height();
                let ann_rect = egui::Rect::from_min_size(
                    egui::pos2(x, y),
                    egui::vec2(w, h),
                );
                let c = egui::Color32::from_rgba_unmultiplied(color[0], color[1], color[2], color[3]);
                painter.rect_filled(ann_rect, 2.0, c);
            }
            Annotation::Note { pos, text } => {
                let x = image_rect.min.x + pos[0] * image_rect.width();
                let y = image_rect.min.y + pos[1] * image_rect.height();
                let center = egui::pos2(x, y);
                let c = egui::Color32::from_rgba_unmultiplied(255, 200, 0, 200);
                painter.circle_filled(center, 8.0, c);
                painter.text(
                    center + egui::vec2(10.0, -10.0),
                    egui::Align2::LEFT_TOP,
                    text,
                    egui::FontId::proportional(12.0),
                    egui::Color32::BLACK,
                );
            }
        }
    }
}

/// Returns the image rect of the rendered PDF page (normal view only), for annotation hit-testing.
pub fn draw_viewer(ui: &mut egui::Ui, state: &AppState) -> Option<egui::Rect> {
    let Some(doc_idx) = state.active_doc else {
        ui.centered_and_justified(|ui| {
            ui.label("Abre un PDF con el botón 📂 Abrir");
        });
        return None;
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
        None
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
        None
    } else {
        // Vista normal
        if let Some(texture) = state.texture_cache.get(&cache_key) {
            let available = ui.available_size();
            let img_size = texture.size_vec2();
            let scale = (available.x / img_size.x)
                .min(available.y / img_size.y)
                .min(1.0);
            let display_size = img_size * scale;
            let mut image_response: Option<egui::Response> = None;
            ui.centered_and_justified(|ui| {
                image_response = Some(ui.image((texture.id(), display_size)));
            });
            if let Some(resp) = image_response {
                draw_annotation_overlays(ui, state, doc_idx, doc.current_page, resp.rect);
                return Some(resp.rect);
            }
            None
        } else {
            ui.centered_and_justified(|ui| {
                ui.spinner();
                ui.label("Renderizando...");
            });
            None
        }
    }
}
