use pdf_editor::text::extractor::TextExtractor;
use pdf_editor::pdf::document::PdfFile;

#[test]
fn test_extract_text_returns_string() {
    let doc = PdfFile::open("assets/test_docs/sample.pdf").unwrap();
    let extractor = TextExtractor::new();
    let text = extractor.extract_page(&doc, 0);
    // El texto puede estar vacío si el PDF es escaneado, pero no debe paniquar
    assert!(text.is_ok(), "extract_page debe devolver Ok: {:?}", text.err());
}

#[test]
fn test_extract_page_out_of_range_returns_error() {
    let doc = PdfFile::open("assets/test_docs/sample.pdf").unwrap();
    let extractor = TextExtractor::new();
    let result = extractor.extract_page(&doc, 9999);
    assert!(result.is_err(), "página fuera de rango debe devolver Err");
}

#[test]
fn test_search_finds_nonempty_query_or_returns_empty() {
    let doc = PdfFile::open("assets/test_docs/sample.pdf").unwrap();
    let extractor = TextExtractor::new();
    // La búsqueda de cadena vacía debe devolver sin resultados (no pánico)
    let results = extractor.search_page(&doc, 0, "");
    assert!(results.is_ok());
    assert!(results.unwrap().is_empty(), "búsqueda vacía no debe dar resultados");
}
