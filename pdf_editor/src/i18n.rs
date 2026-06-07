use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Language {
    EnUs,
    EsEs,
}

impl Language {
    pub fn lang_id(&self) -> LanguageIdentifier {
        match self {
            Language::EnUs => "en-US".parse().unwrap(),
            Language::EsEs => "es-ES".parse().unwrap(),
        }
    }

    pub fn ftl_source(&self) -> &'static str {
        match self {
            Language::EnUs => include_str!("../locales/en-US/main.ftl"),
            Language::EsEs => include_str!("../locales/es-ES/main.ftl"),
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Language::EnUs => "English",
            Language::EsEs => "Español",
        }
    }
}

pub struct Translator {
    bundle: FluentBundle<FluentResource>,
    current: Language,
}

impl Translator {
    pub fn new(lang: Language) -> Self {
        let bundle = build_bundle(lang);
        Self { bundle, current: lang }
    }

    pub fn set_language(&mut self, lang: Language) {
        self.bundle = build_bundle(lang);
        self.current = lang;
    }

    pub fn current_language(&self) -> Language {
        self.current
    }

    pub fn get(&self, key: &str) -> String {
        self.get_with_args(key, None)
    }

    pub fn get_with_args(&self, key: &str, args: Option<&FluentArgs>) -> String {
        let msg = match self.bundle.get_message(key) {
            Some(m) => m,
            None => return key.to_string(),
        };
        let pattern = match msg.value() {
            Some(p) => p,
            None => return key.to_string(),
        };
        let mut errors = vec![];
        let result = self.bundle.format_pattern(pattern, args, &mut errors).to_string();
        debug_assert!(
            errors.is_empty(),
            "Errores de formateo Fluent para key (verifica que las variables FluentArgs coinciden con el .ftl): {:?}",
            errors
        );
        result
    }
}

fn build_bundle(lang: Language) -> FluentBundle<FluentResource> {
    let lang_id = lang.lang_id();
    let mut bundle = FluentBundle::new(vec![lang_id]);
    let resource = FluentResource::try_new(lang.ftl_source().to_string())
        .expect("FTL inválido");
    bundle.add_resource(resource).expect("Error añadiendo recurso FTL");
    bundle
}
