use crate::error::{PdfError, Result};
use crate::pdf::document::PdfFile;
use pdfium_render::prelude::*;

/// Bitmap RGBA listo para convertir a textura egui.
pub struct PageBitmap {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

pub struct PageRenderer;

impl PageRenderer {
    pub fn new() -> Self {
        Self
    }

    /// Renderiza la página `page_index` al `zoom` dado (1.0 = 96 DPI).
    pub fn render_page(&self, doc: &PdfFile, page_index: u16, zoom: f32) -> Result<PageBitmap> {
        let count = doc.page_count();
        if page_index >= count {
            return Err(PdfError::PageOutOfRange(page_index, count));
        }

        let page = doc
            .document()
            .pages()
            .get(page_index as i32)
            .map_err(|e| PdfError::RenderError(page_index, e.to_string()))?;

        let (pdf_w, pdf_h) = (
            page.page_size().width().value,
            page.page_size().height().value,
        );

        // Convertir puntos PDF a píxeles: 1 punto = 1/72 pulgadas; usamos 96 DPI base
        let px_w = (pdf_w * zoom * 96.0 / 72.0) as u16;
        let px_h = (pdf_h * zoom * 96.0 / 72.0) as u16;

        // pdfium-render 0.9.x: set_target_width/height toman i32
        let render_config = PdfRenderConfig::new()
            .set_target_width(px_w as i32)
            .set_target_height(px_h as i32);

        let bitmap = page
            .render_with_config(&render_config)
            .map_err(|e| PdfError::RenderError(page_index, e.to_string()))?;

        let width = bitmap.width() as u32;
        let height = bitmap.height() as u32;

        // pdfium devuelve BGRA en Windows; convertimos a RGBA
        // pdfium-render 0.9.x: método renombrado a as_raw_bytes()
        let raw = bitmap.as_raw_bytes();
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for chunk in raw.chunks(4) {
            rgba.push(chunk[2]); // R
            rgba.push(chunk[1]); // G
            rgba.push(chunk[0]); // B
            rgba.push(chunk.get(3).copied().unwrap_or(255)); // A
        }

        Ok(PageBitmap {
            data: rgba,
            width,
            height,
        })
    }
}

impl Default for PageRenderer {
    fn default() -> Self {
        Self::new()
    }
}
