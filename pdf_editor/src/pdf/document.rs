use crate::error::{PdfError, Result};
use once_cell::sync::OnceCell;
use pdfium_render::prelude::{self as pdfium, Pdfium};

// Singleton global de Pdfium — solo puede existir una instancia por proceso.
static PDFIUM: OnceCell<Pdfium> = OnceCell::new();

fn get_pdfium() -> Result<&'static Pdfium> {
    if let Some(p) = PDFIUM.get() {
        return Ok(p);
    }
    let bindings =
        Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./pdfium/bin/"))
            .or_else(|_| {
                Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./pdfium/"))
            })
            .or_else(|_| Pdfium::bind_to_system_library())
            .map_err(|e| PdfError::LoadError(format!("No se pudo enlazar pdfium: {e}")))?;
    let pdfium = Pdfium::new(bindings);
    // Ignoramos el error si ya fue inicializado por otro hilo entre la comprobación y aquí
    let _ = PDFIUM.set(pdfium);
    Ok(PDFIUM.get().unwrap())
}

/// Wrapper sobre el documento PDF de pdfium-render.
/// Renombrado a PdfFile para evitar colisión con pdfium_render::prelude::PdfDocument.
pub struct PdfFile {
    document: pdfium::PdfDocument<'static>,
}

impl PdfFile {
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let pdfium = get_pdfium()?;
        let document = unsafe {
            std::mem::transmute::<pdfium::PdfDocument<'_>, pdfium::PdfDocument<'static>>(
                pdfium
                    .load_pdf_from_file(path.as_ref(), None)
                    .map_err(|e| PdfError::LoadError(e.to_string()))?,
            )
        };
        Ok(Self { document })
    }

    pub fn page_count(&self) -> u16 {
        self.document.pages().len() as u16
    }

    /// Devuelve (ancho, alto) en puntos PDF (72 DPI base).
    pub fn page_size(&self, page_index: u16) -> Result<(f32, f32)> {
        let count = self.page_count();
        if page_index >= count {
            return Err(PdfError::PageOutOfRange(page_index, count));
        }
        let page = self
            .document
            .pages()
            .get(page_index as i32)
            .map_err(|e| PdfError::RenderError(page_index, e.to_string()))?;
        let size = page.page_size();
        Ok((size.width().value, size.height().value))
    }

    pub(crate) fn document(&self) -> &pdfium::PdfDocument<'static> {
        &self.document
    }
}
