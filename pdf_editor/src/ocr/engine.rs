use crate::error::{PdfError, Result};

/// Motor OCR que llama al ejecutable `tesseract` como subproceso.
///
/// # Prerequisito
/// El ejecutable `tesseract` debe estar instalado y disponible en el PATH.
/// Descarga: <https://github.com/UB-Mannheim/tesseract/wiki>
///
/// # Notas
/// - `ocr_image_bytes` espera bytes PNG como entrada.
/// - Un resultado `Ok("")` es válido e indica que no se detectó texto en la imagen.
pub struct OcrEngine {
    lang: String,
}

impl OcrEngine {
    /// Crea un motor OCR para el idioma dado.
    /// `lang` es el código Tesseract: `"eng"` (inglés), `"spa"` (español).
    /// No valida que tesseract esté instalado — el error aparece al llamar `ocr_image_bytes`.
    pub fn new(lang: &str) -> Self {
        Self { lang: lang.to_string() }
    }

    /// Ejecuta OCR sobre bytes PNG. Devuelve el texto extraído.
    ///
    /// Devuelve `Ok("")` si la imagen no contiene texto detectable.
    /// Devuelve `Err` si tesseract no está instalado, la imagen no es PNG válida,
    /// o el proceso falla con código de error no cero.
    pub fn ocr_image_bytes(&self, image_bytes: &[u8]) -> Result<String> {
        let tmp_dir = tempfile::tempdir()
            .map_err(|e| PdfError::Io(e))?;

        let input_path = tmp_dir.path().join("input.png");
        let output_base = tmp_dir.path().join("output");
        let output_txt = tmp_dir.path().join("output.txt");

        // Escribir imagen PNG temporal
        std::fs::write(&input_path, image_bytes)
            .map_err(|e| PdfError::LoadError(format!("al escribir imagen PNG temporal: {e}")))?;

        // Ejecutar tesseract CLI
        let cmd_output = std::process::Command::new("tesseract")
            .arg(&input_path)
            .arg(&output_base)
            .arg("-l")
            .arg(&self.lang)
            .output()
            .map_err(|e| PdfError::LoadError(format!(
                "No se pudo ejecutar tesseract: {e}. \
                 ¿Está instalado y en el PATH? \
                 Descarga: https://github.com/UB-Mannheim/tesseract/wiki"
            )))?;

        // Loggear stderr de tesseract si contiene información útil
        let stderr = String::from_utf8_lossy(&cmd_output.stderr);
        if !stderr.trim().is_empty() {
            log::warn!("tesseract stderr: {stderr}");
        }

        if !cmd_output.status.success() {
            return Err(PdfError::LoadError(format!(
                "tesseract falló (código {}): {stderr}",
                cmd_output.status
            )));
        }

        // Tesseract puede no crear output.txt si no detecta texto en algunas versiones
        if !output_txt.exists() {
            log::warn!("tesseract no generó output.txt — imagen posiblemente sin texto");
            return Ok(String::new());
        }

        // Leer texto generado
        let text = std::fs::read_to_string(&output_txt)
            .map_err(|e| PdfError::LoadError(format!("al leer texto OCR generado: {e}")))?;

        Ok(text)
    }

    pub fn lang(&self) -> &str {
        &self.lang
    }
}
