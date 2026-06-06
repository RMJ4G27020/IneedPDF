use pdf_editor::i18n::{Language, Translator};

#[test]
fn test_translator_returns_english_string() {
    let t = Translator::new(Language::EnUs);
    let result = t.get("toolbar-open");
    assert_eq!(result, "Open", "EN: toolbar-open debe ser 'Open'");
}

#[test]
fn test_translator_returns_spanish_string() {
    let t = Translator::new(Language::EsEs);
    let result = t.get("toolbar-open");
    assert_eq!(result, "Abrir", "ES: toolbar-open debe ser 'Abrir'");
}

#[test]
fn test_translator_fallback_on_missing_key() {
    let t = Translator::new(Language::EnUs);
    let result = t.get("key-que-no-existe");
    assert_eq!(result, "key-que-no-existe");
}

#[test]
fn test_translator_switch_language() {
    let mut t = Translator::new(Language::EnUs);
    assert_eq!(t.get("toolbar-zoom-in"), "Zoom In");
    t.set_language(Language::EsEs);
    assert_eq!(t.get("toolbar-zoom-in"), "Acercar");
}
