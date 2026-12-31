pub fn is_en(lang: &str) -> bool {
    lang.trim().to_lowercase().starts_with("en")
}

pub fn tr<'a>(lang: &str, zh: &'a str, en: &'a str) -> &'a str {
    if is_en(lang) {
        en
    } else {
        zh
    }
}
