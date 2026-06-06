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

#[test]
fn test_translator_get_with_args_interpolates_variables() {
    use fluent_bundle::FluentArgs;
    let t = Translator::new(Language::EnUs);
    let mut args = FluentArgs::new();
    args.set("current", 3u64);
    args.set("total", 10u64);
    let result = t.get_with_args("viewer-page-of", Some(&args));
    assert!(result.contains("3"), "debe contener el número de página actual: {result}");
    assert!(result.contains("10"), "debe contener el total de páginas: {result}");
}
