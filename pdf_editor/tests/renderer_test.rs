use pdf_editor::pdf::{document::PdfFile, renderer::PageRenderer, worker::{RenderRequest, RenderWorker}};

#[test]
fn test_render_page_returns_correct_dimensions() {
    let doc = PdfFile::open("assets/test_docs/sample.pdf").unwrap();
    let renderer = PageRenderer::new();
    let bitmap = renderer.render_page(&doc, 0, 1.0).unwrap();

    assert!(!bitmap.data.is_empty(), "el bitmap no debe estar vacío");
    assert_eq!(
        bitmap.data.len(),
        (bitmap.width * bitmap.height * 4) as usize,
        "el buffer RGBA debe tener el tamaño correcto"
    );
}

#[test]
fn test_render_page_zoom_doubles_size() {
    let doc = PdfFile::open("assets/test_docs/sample.pdf").unwrap();
    let renderer = PageRenderer::new();
    let bitmap_1x = renderer.render_page(&doc, 0, 1.0).unwrap();
    let bitmap_2x = renderer.render_page(&doc, 0, 2.0).unwrap();

    assert_eq!(bitmap_2x.width, bitmap_1x.width * 2);
    assert_eq!(bitmap_2x.height, bitmap_1x.height * 2);
}

#[test]
fn test_worker_renders_page_via_channel() {
    use std::time::Duration;

    let worker = RenderWorker::spawn();
    worker
        .send(RenderRequest {
            path: "assets/test_docs/sample.pdf".to_string(),
            page_index: 0,
            zoom: 1.0,
            request_id: 42,
        })
        .unwrap();

    let result = worker
        .receiver()
        .recv_timeout(Duration::from_secs(10))
        .expect("debe recibir resultado en 10 segundos");

    assert_eq!(result.request_id, 42);
    assert!(result.bitmap.is_ok(), "el renderizado debe ser exitoso: {:?}", result.bitmap.err());
}
