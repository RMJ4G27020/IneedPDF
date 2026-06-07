use pdf_editor::pdf::{document::PdfFile, renderer::PageRenderer};

fn main() {
    divan::main();
}

#[divan::bench]
fn bench_render_page_zoom_1x(bencher: divan::Bencher) {
    let doc = PdfFile::open("assets/test_docs/sample.pdf")
        .expect("PDF de prueba debe existir en assets/test_docs/sample.pdf");
    let renderer = PageRenderer::new();
    bencher.bench(|| {
        renderer.render_page(&doc, 0, 1.0).unwrap()
    });
}

#[divan::bench]
fn bench_render_page_zoom_2x(bencher: divan::Bencher) {
    let doc = PdfFile::open("assets/test_docs/sample.pdf")
        .expect("PDF de prueba debe existir");
    let renderer = PageRenderer::new();
    bencher.bench(|| {
        renderer.render_page(&doc, 0, 2.0).unwrap()
    });
}

#[divan::bench]
fn bench_render_page_zoom_0_5x(bencher: divan::Bencher) {
    let doc = PdfFile::open("assets/test_docs/sample.pdf")
        .expect("PDF de prueba debe existir");
    let renderer = PageRenderer::new();
    bencher.bench(|| {
        renderer.render_page(&doc, 0, 0.5).unwrap()
    });
}
