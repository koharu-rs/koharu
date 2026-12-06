use icu_normalizer::ComposingNormalizerBorrowed;
use icu_properties::CodePointMapData;
use icu_properties::props::Script;

const NUMERIC_EXTRA_CHARS: &str = ".,:/-+*=%#$€£¥°!?()[]{}<>~…'\"·・−×÷‰ ";
const NON_EN_LATIN_HEADS: &[&str] = &[
    "es",
    "fr",
    "de",
    "it",
    "pt",
    "nl",
    "pl",
    "id",
    "vi",
    "tr",
    "ro",
    "cs",
    "sv",
    "no",
    "da",
    "fi",
    "hu",
    "ca",
    "ms",
    "tl",
    "spanish",
    "french",
    "german",
    "italian",
    "portuguese",
    "dutch",
    "polish",
    "indonesian",
    "vietnamese",
    "turkish",
    "romanian",
    "czech",
    "swedish",
    "norwegian",
    "danish",
    "finnish",
    "hungarian",
    "catalan",
    "malay",
    "tagalog",
];

pub(super) fn nfkc(text: &str) -> String {
    ComposingNormalizerBorrowed::new_nfkc()
        .normalize(text)
        .into_owned()
}

/// Returns `Some(passthrough_text)` when `raw` does not need an LLM call
/// (empty, pure punctuation, number, or already written in `target_lang`).
pub(super) fn bypass_text(
    raw: &str,
    source_lang: Option<&str>,
    target_lang: &str,
) -> Option<String> {
    if raw.trim().is_empty() {
        return Some(String::new());
    }
    let norm = nfkc(raw);
    let trimmed = norm.trim();
    if trimmed.is_empty() {
        return Some(String::new());
    }
    if is_numeric_only(trimmed) || is_punctuation_only(trimmed) {
        return Some(trimmed.to_owned());
    }
    if is_already_target_lang(trimmed, source_lang.unwrap_or(""), target_lang) {
        return Some(trimmed.to_owned());
    }
    None
}

fn is_numeric_only(norm: &str) -> bool {
    let mut has_digit = false;
    for ch in norm.chars() {
        if ch.is_ascii_digit() || ch.is_numeric() {
            has_digit = true;
        } else if NUMERIC_EXTRA_CHARS.contains(ch) || ch.is_whitespace() {
            continue;
        } else {
            return false;
        }
    }
    has_digit
}

fn is_punctuation_only(norm: &str) -> bool {
    norm.chars().all(|ch| !ch.is_alphanumeric())
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum BlockScript {
    Latin,
    Kana,
    Han,
    Hangul,
    Cyrillic,
    Arabic,
    Greek,
    Devanagari,
    Thai,
    Other,
}

fn char_script(ch: char) -> Option<BlockScript> {
    if !ch.is_alphabetic() {
        return None;
    }
    let script = CodePointMapData::<Script>::new().get(ch);
    Some(match script {
        Script::Latin => BlockScript::Latin,
        Script::Hiragana | Script::Katakana => BlockScript::Kana,
        Script::Han => BlockScript::Han,
        Script::Hangul => BlockScript::Hangul,
        Script::Cyrillic => BlockScript::Cyrillic,
        Script::Arabic => BlockScript::Arabic,
        Script::Greek => BlockScript::Greek,
        Script::Devanagari => BlockScript::Devanagari,
        Script::Thai => BlockScript::Thai,
        _ => BlockScript::Other,
    })
}

fn lang_head(lang: &str) -> String {
    lang.trim()
        .to_ascii_lowercase()
        .split(['-', '_', ' '])
        .next()
        .unwrap_or("")
        .to_owned()
}

fn is_already_target_lang(norm: &str, source_lang: &str, target_lang: &str) -> bool {
    let mut has_latin = false;
    let mut has_kana = false;
    let mut has_han = false;
    let mut has_hangul = false;
    let mut has_cyrillic = false;
    let mut has_arabic = false;
    let mut has_greek = false;
    let mut has_devanagari = false;
    let mut has_thai = false;
    let mut has_other = false;
    let mut any = false;

    for ch in norm.chars() {
        let Some(s) = char_script(ch) else {
            continue;
        };
        any = true;
        match s {
            BlockScript::Latin => has_latin = true,
            BlockScript::Kana => has_kana = true,
            BlockScript::Han => has_han = true,
            BlockScript::Hangul => has_hangul = true,
            BlockScript::Cyrillic => has_cyrillic = true,
            BlockScript::Arabic => has_arabic = true,
            BlockScript::Greek => has_greek = true,
            BlockScript::Devanagari => has_devanagari = true,
            BlockScript::Thai => has_thai = true,
            BlockScript::Other => has_other = true,
        }
    }
    if !any {
        return false;
    }

    let only_latin = has_latin
        && !(has_kana
            || has_han
            || has_hangul
            || has_cyrillic
            || has_arabic
            || has_greek
            || has_devanagari
            || has_thai
            || has_other);
    let only_han = has_han
        && !(has_latin
            || has_kana
            || has_hangul
            || has_cyrillic
            || has_arabic
            || has_greek
            || has_devanagari
            || has_thai
            || has_other);
    let only_hangul = has_hangul
        && !(has_latin
            || has_kana
            || has_han
            || has_cyrillic
            || has_arabic
            || has_greek
            || has_devanagari
            || has_thai
            || has_other);

    let tl = target_lang.trim().to_ascii_lowercase();
    let tl_head = lang_head(target_lang);
    let sl_head = lang_head(source_lang);

    if matches!(tl_head.as_str(), "en" | "english") {
        if only_latin && !NON_EN_LATIN_HEADS.contains(&sl_head.as_str()) {
            let mut letters = norm.chars().filter(|c| c.is_alphabetic());
            let count = letters.clone().count();
            if count <= 3 {
                return false;
            }
            let first = letters.next().map(|c| c.to_ascii_lowercase());
            if letters.all(|c| Some(c.to_ascii_lowercase()) == first) {
                return false;
            }
            return true;
        }
        return false;
    }

    if matches!(tl_head.as_str(), "ja" | "jp" | "japanese") {
        let only_ja = (has_kana)
            && !(has_latin
                || has_hangul
                || has_cyrillic
                || has_arabic
                || has_greek
                || has_devanagari
                || has_thai
                || has_other);
        if only_ja {
            return true;
        }
        return only_han && !matches!(sl_head.as_str(), "zh" | "chinese");
    }

    if matches!(tl_head.as_str(), "ko" | "korean") {
        return only_hangul;
    }

    if matches!(tl_head.as_str(), "zh" | "chinese") || tl.contains("chinese") {
        return only_han && !matches!(sl_head.as_str(), "ja" | "jp" | "japanese");
    }

    if matches!(
        tl_head.as_str(),
        "ru" | "russian" | "uk" | "ukrainian" | "be" | "bg"
    ) {
        return has_cyrillic
            && !(has_latin
                || has_kana
                || has_han
                || has_hangul
                || has_arabic
                || has_greek
                || has_devanagari
                || has_thai
                || has_other);
    }

    if matches!(tl_head.as_str(), "ar" | "arabic" | "fa" | "ur") {
        return has_arabic
            && !(has_latin
                || has_kana
                || has_han
                || has_hangul
                || has_cyrillic
                || has_greek
                || has_devanagari
                || has_thai
                || has_other);
    }

    if tl_head == "el" || tl.contains("greek") {
        return has_greek
            && !(has_latin
                || has_kana
                || has_han
                || has_hangul
                || has_cyrillic
                || has_arabic
                || has_devanagari
                || has_thai
                || has_other);
    }

    if tl_head == "hi" || tl.contains("hindi") {
        return has_devanagari
            && !(has_latin
                || has_kana
                || has_han
                || has_hangul
                || has_cyrillic
                || has_arabic
                || has_greek
                || has_thai
                || has_other);
    }

    if tl_head == "th" || tl.contains("thai") {
        return has_thai
            && !(has_latin
                || has_kana
                || has_han
                || has_hangul
                || has_cyrillic
                || has_arabic
                || has_greek
                || has_devanagari
                || has_other);
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_numbers_punctuation_and_target_english() {
        assert_eq!(bypass_text("   ", None, "en-US"), Some(String::new()));
        assert_eq!(bypass_text("！？…", None, "en-US"), Some("!?...".into()));
        assert_eq!(bypass_text("12:30", None, "en-US"), Some("12:30".into()));
        assert_eq!(bypass_text("OK!", None, "en-US"), None); // <= 3 Latin letters kept for SFX/acronym context
        assert_eq!(
            bypass_text("Hello world", Some("ja"), "en-US"),
            Some("Hello world".into())
        );
        assert_eq!(bypass_text("おはよう", Some("ja"), "en-US"), None);
    }
}
