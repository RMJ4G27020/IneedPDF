use crate::error::{PdfError, Result};

/// Motor OCR que llama al ejecutable `tesseract` como subproceso.
/// No requiere compilar C++ — solo necesita `tesseract` instalado en el PATH.
pub struct OcrEngine {
    lang: String,
}

impl OcrEngine {
    /// Crea un motor OCR para el idioma dado ("eng", "spa", etc.).
    /// No falla si tesseract no está instalado — los errores se detectan al llamar `ocr_image_bytes`.
    pub fn new(lang: &str) -> Self {
        Self {
            lang: lang.to_string(),
        }
    }

    /// Ejecuta OCR sobre bytes de imagen PNG. Devuelve el texto extraído.
    /// Devuelve error si tesseract no está instalado o la imagen es inválida.
    pub fn ocr_image_bytes(&self, image_bytes: &[u8]) -> Result<String> {
        // Crear directorio temporal
        let tmp_dir = tempfile::tempdir().map_err(PdfError::Io)?;

        // Escribir la imagen PNG a un archivo temporal
        let input_path = tmp_dir.path().join("input.png");
        let output_base = tmp_dir.path().join("output");
        let output_txt = tmp_dir.path().join("output.txt");

        std::fs::write(&input_path, image_bytes)?;

        // Llamar a tesseract CLI
        let output = std::process::Command::new("tesseract")
            .arg(&input_path)
            .arg(&output_base)
            .arg("-l")
            .arg(&self.lang)
            .output()
            .map_err(|e| {
                PdfError::LoadError(format!(
                    "No se pudo ejecutar tesseract: {e}. ¿Está instalado y en el PATH? \
                     Descarga desde https://github.com/UB-Mannheim/tesseract/wiki"
                ))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(PdfError::RenderError(
                0,
                format!("tesseract falló (código {}): {stderr}", output.status),
            ));
        }

        // Leer el texto generado
        let text = std::fs::read_to_string(&output_txt).map_err(PdfError::Io)?;

        Ok(text)
    }

    pub fn lang(&self) -> &str {
        &self.lang
    }
}
