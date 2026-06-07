use pdf_editor::annotation::model::{Annotation, AnnotationStore};

#[test]
fn test_add_annotation_increases_count() {
    let mut store = AnnotationStore::new();
    store.add(0, 0, Annotation::Highlight { rect: [0.1, 0.2, 0.3, 0.4], color: [255, 255, 0, 128] });
    assert_eq!(store.get(0, 0).len(), 1);
}

#[test]
fn test_clear_page_annotations() {
    let mut store = AnnotationStore::new();
    store.add(0, 0, Annotation::Highlight { rect: [0.0, 0.0, 0.5, 0.1], color: [255, 255, 0, 128] });
    store.add(0, 1, Annotation::Note { pos: [0.5, 0.5], text: "Nota".to_string() });
    store.clear_page(0, 0);
    assert!(store.get(0, 0).is_empty());
    assert_eq!(store.get(0, 1).len(), 1);
}

#[test]
fn test_get_nonexistent_page_returns_empty() {
    let store = AnnotationStore::new();
    assert!(store.get(99, 99).is_empty());
}
