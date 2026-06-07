use std::collections::HashMap;

/// Una anotación visual sobre una página PDF.
/// `rect` es [x, y, w, h] normalizado [0.0, 1.0] relativo al tamaño de la página.
/// `color` es RGBA [r, g, b, a] donde a=128 es semitransparente.
#[derive(Debug, Clone)]
pub enum Annotation {
    /// Resaltado rectangular semitransparente.
    Highlight { rect: [f32; 4], color: [u8; 4] },
    /// Nota de texto anclada en una posición.
    Note { pos: [f32; 2], text: String },
}

/// Almacén de anotaciones: (doc_idx, page_idx) → Vec<Annotation>.
pub struct AnnotationStore {
    data: HashMap<(usize, u16), Vec<Annotation>>,
}

impl AnnotationStore {
    pub fn new() -> Self {
        Self { data: HashMap::new() }
    }

    pub fn add(&mut self, doc_idx: usize, page_idx: u16, annotation: Annotation) {
        self.data.entry((doc_idx, page_idx)).or_default().push(annotation);
    }

    pub fn get(&self, doc_idx: usize, page_idx: u16) -> &[Annotation] {
        self.data.get(&(doc_idx, page_idx)).map(|v| v.as_slice()).unwrap_or(&[])
    }

    pub fn clear_page(&mut self, doc_idx: usize, page_idx: u16) {
        self.data.remove(&(doc_idx, page_idx));
    }

    pub fn clear_doc(&mut self, doc_idx: usize) {
        self.data.retain(|(d, _), _| *d != doc_idx);
    }
}

impl Default for AnnotationStore {
    fn default() -> Self {
        Self::new()
    }
}
