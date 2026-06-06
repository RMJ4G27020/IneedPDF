use pdf_editor::ocr::engine::OcrEngine;

fn tesseract_available() -> bool {
    std::process::Command::new("tesseract")
        .arg("--version")
        .output()
        .is_ok()
}

#[test]
fn test_ocr_engine_detect_installation() {
    // Este test siempre pasa — solo verifica que podemos detectar si tesseract está instalado
    let available = tesseract_available();
    eprintln!("Tesseract disponible: {available}");
    // No assert — es informativo
}

#[test]
fn test_ocr_returns_string_or_skips_if_not_installed() {
    if !tesseract_available() {
        eprintln!("SKIP: tesseract CLI no encontrado en PATH. Instala desde https://github.com/UB-Mannheim/tesseract/wiki");
        return;
    }
    let engine = OcrEngine::new("eng");
    // Imagen PNG 10x10 blanca — sin texto, resultado puede ser vacío o whitespace
    let png_white = create_white_png(10, 10);
    let result = engine.ocr_image_bytes(&png_white);
    assert!(
        result.is_ok(),
        "OCR no debe retornar error en imagen PNG blanca válida: {:?}",
        result.err()
    );
}

/// Crea un PNG blanco de tamaño w x h en memoria
fn create_white_png(w: u32, h: u32) -> Vec<u8> {
    let img = image::RgbImage::from_pixel(w, h, image::Rgb([255u8, 255, 255]));
    let mut bytes = Vec::new();
    image::DynamicImage::ImageRgb8(img)
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .expect("debe poder crear PNG en memoria");
    bytes
}
