use crate::error::{PdfError, Result};
use crate::pdf::document::PdfFile;

/// Resultado de búsqueda en una página.
#[derive(Debug, Clone)]
pub struct TextMatch {
    /// Texto que coincide.
    pub text: String,
    /// Rectángulo normalizado [0.0, 1.0] relativo al tamaño de la página: (x, y, w, h).
    /// Placeholder [0,0,0,0] — rect real requiere PdfPageText::chars() por carácter.
    pub rect: [f32; 4],
}

pub struct TextExtractor;

impl TextExtractor {
    pub fn new() -> Self {
        Self
    }

    /// Extrae todo el texto de una página como String.
    pub fn extract_page(&self, doc: &PdfFile, page_index: u16) -> Result<String> {
        let count = doc.page_count();
        if page_index >= count {
            return Err(PdfError::PageOutOfRange(page_index, count));
        }
        let page = doc
            .document()
            .pages()
            .get(page_index as i32)
            .map_err(|e| PdfError::RenderError(page_index, e.to_string()))?;
        let text = page
            .text()
            .map_err(|e| PdfError::RenderError(page_index, e.to_string()))?;
        Ok(text.all())
    }

    /// Busca `query` (case-insensitive) en la página.
    /// Devuelve Vec vacío si la query es vacía o no hay coincidencias.
    pub fn search_page(&self, doc: &PdfFile, page_index: u16, query: &str) -> Result<Vec<TextMatch>> {
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let full_text = self.extract_page(doc, page_index)?;
        let lower_text = full_text.to_lowercase();
        let lower_query = query.to_lowercase();
        let mut results = Vec::new();
        let mut start = 0;
        while let Some(pos) = lower_text[start..].find(&lower_query) {
            let abs_pos = start + pos;
            let matched = &lower_text[abs_pos..abs_pos + lower_query.len()];
            results.push(TextMatch {
                text: matched.to_string(),
                rect: [0.0, 0.0, 0.0, 0.0],
            });
            start = abs_pos + lower_query.len();
        }
        Ok(results)
    }
}

impl Default for TextExtractor {
    fn default() -> Self {
        Self::new()
    }
}
