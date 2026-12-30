//! The two languages of the content.

use serde_json::Value;

/// A language of the web app and of course content.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Locale {
    /// English, also used for unknown languages.
    #[default]
    En,
    /// Vietnamese.
    Vi,
}

impl Locale {
    /// Reads a language code. Anything but `vi` is English.
    #[must_use]
    pub fn parse(value: Option<&str>) -> Self {
        if value == Some("vi") {
            Self::Vi
        } else {
            Self::En
        }
    }
}

/// A text written in one or both languages.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LocalizedText {
    /// The English text.
    pub en: Option<String>,
    /// The Vietnamese text.
    pub vi: Option<String>,
}

impl LocalizedText {
    /// The text in `locale`, or in the other language when it is empty.
    #[must_use]
    pub fn pick(&self, locale: Locale) -> Option<&str> {
        let (first, second) = match locale {
            Locale::En => (&self.en, &self.vi),
            Locale::Vi => (&self.vi, &self.en),
        };
        non_empty(first.as_deref()).or_else(|| non_empty(second.as_deref()))
    }
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|text| !text.trim().is_empty() && !is_empty_document(text))
}

/// A cleared rich-text editor saves a `TipTap` document without any text.
fn is_empty_document(text: &str) -> bool {
    text.starts_with(r#"{"type":"doc""#)
        && serde_json::from_str::<Value>(text).is_ok_and(|document| !has_text(&document))
}

fn has_text(node: &Value) -> bool {
    match node {
        Value::Object(fields) => {
            fields.get("text").is_some_and(Value::is_string) || fields.values().any(has_text)
        }
        Value::Array(items) => items.iter().any(has_text),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: &str = r#"{"type":"doc","content":[{"type":"paragraph"}]}"#;
    const FILLED: &str = r#"{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"Mô tả"}]}]}"#;

    fn text(en: Option<&str>, vi: Option<&str>) -> LocalizedText {
        LocalizedText {
            en: en.map(str::to_owned),
            vi: vi.map(str::to_owned),
        }
    }

    #[test]
    fn unknown_and_missing_languages_are_english() {
        assert_eq!(Locale::parse(Some("vi")), Locale::Vi);
        assert_eq!(Locale::parse(Some("fr")), Locale::En);
        assert_eq!(Locale::parse(None), Locale::En);
    }

    #[test]
    fn picks_the_language_and_falls_back_to_the_other_one() {
        assert_eq!(text(Some("A"), Some("B")).pick(Locale::Vi), Some("B"));
        assert_eq!(text(Some("A"), Some("  ")).pick(Locale::Vi), Some("A"));
        assert_eq!(text(None, Some("B")).pick(Locale::En), Some("B"));
        assert_eq!(text(None, None).pick(Locale::En), None);
    }

    #[test]
    fn an_empty_editor_document_counts_as_empty() {
        assert_eq!(
            text(Some(EMPTY), Some(FILLED)).pick(Locale::En),
            Some(FILLED)
        );
        assert_eq!(text(Some(EMPTY), Some(EMPTY)).pick(Locale::En), None);
    }

    #[test]
    fn broken_json_is_shown_as_it_is() {
        let broken = r#"{"type":"doc""#;
        assert_eq!(text(Some(broken), None).pick(Locale::En), Some(broken));
    }
}
