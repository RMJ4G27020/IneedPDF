use pdf_editor::pdf::document::PdfFile;

#[test]
fn test_load_pdf_returns_page_count() {
    let doc = PdfFile::open("assets/test_docs/sample.pdf")
        .expect("debe cargar el PDF");
    assert!(doc.page_count() > 0, "el documento debe tener al menos 1 página");
}

#[test]
fn test_page_size_is_positive() {
    let doc = PdfFile::open("assets/test_docs/sample.pdf").unwrap();
    let (w, h) = doc.page_size(0).unwrap();
    assert!(w > 0.0 && h > 0.0, "el tamaño de página debe ser positivo");
}

#[test]
fn test_page_out_of_range_returns_error() {
    let doc = PdfFile::open("assets/test_docs/sample.pdf").unwrap();
    let result = doc.page_size(9999);
    assert!(result.is_err(), "debe devolver error para página fuera de rango");
}
