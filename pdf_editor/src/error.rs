use thiserror::Error;

#[derive(Error, Debug)]
pub enum PdfError {
    #[error("No se pudo cargar el PDF: {0}")]
    LoadError(String),
    #[error("Página {0} fuera de rango (total: {1})")]
    PageOutOfRange(u16, u16),
    #[error("Error al renderizar la página {0}: {1}")]
    RenderError(u16, String),
    #[error("Error de IO: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, PdfError>;
