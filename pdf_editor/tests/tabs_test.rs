use pdf_editor::state::AppState;
use std::path::PathBuf;

#[test]
fn test_close_document_updates_active_doc() {
    let mut state = AppState::new();
    // Simular 2 documentos abiertos
    state.open_document(PathBuf::from("a.pdf"), 5);
    state.open_document(PathBuf::from("b.pdf"), 3);
    assert_eq!(state.documents.len(), 2);
    assert_eq!(state.active_doc, Some(1));

    state.close_document(1);
    assert_eq!(state.documents.len(), 1);
    assert_eq!(state.active_doc, Some(0));
}

#[test]
fn test_close_last_document_leaves_no_active() {
    let mut state = AppState::new();
    state.open_document(PathBuf::from("a.pdf"), 5);
    state.close_document(0);
    assert!(state.documents.is_empty());
    assert_eq!(state.active_doc, None);
}

#[test]
fn test_switch_to_document() {
    let mut state = AppState::new();
    state.open_document(PathBuf::from("a.pdf"), 5);
    state.open_document(PathBuf::from("b.pdf"), 3);
    state.switch_to(0);
    assert_eq!(state.active_doc, Some(0));
}
