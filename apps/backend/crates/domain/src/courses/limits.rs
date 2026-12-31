//! What the texts and numbers of a course may be. The API's document shows these limits, so that
//! forms can check them too.

use std::ops::RangeInclusive;

use serde_json::Value;

use crate::{error::AppError, locale::LocalizedText};

/// Characters of a title, in each language that has one.
pub const TITLE: RangeInclusive<usize> = 3..=100;
/// Most characters of a short description.
pub const MAX_SMALL_DESCRIPTION: usize = 200;
/// Characters of a slug.
pub const SLUG: RangeInclusive<usize> = 3..=100;
/// Whole dollars. Stripe charges at most 999,999.99.
pub const PRICE: RangeInclusive<i32> = 0..=999_999;
/// Hours.
pub const DURATION: RangeInclusive<i32> = 1..=500;

/// Checks the length of a title in each language that has one.
///
/// # Errors
///
/// `INVALID_COURSE`.
pub fn check_title(title: &LocalizedText) -> Result<(), AppError> {
    let is_fine = filled(title).all(|text| TITLE.contains(&text.trim().chars().count()));
    require(is_fine, "a title needs 3 to 100 characters")
}

/// Checks that a long text is a document of the editor. Pages cannot show anything else.
///
/// # Errors
///
/// `INVALID_COURSE`.
pub fn check_document(text: &LocalizedText) -> Result<(), AppError> {
    let is_document = |text: &str| {
        serde_json::from_str::<Value>(text)
            .is_ok_and(|document| document.get("type").and_then(Value::as_str) == Some("doc"))
    };
    require(
        filled(text).all(is_document),
        "a description must be a document of the editor",
    )
}

/// Whether `slug` works as a part of a web address: lowercase letters and digits, with single
/// hyphens between them.
#[must_use]
pub fn is_slug(slug: &str) -> bool {
    let is_word = |word: &str| {
        !word.is_empty()
            && word
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    };
    SLUG.contains(&slug.len()) && slug.split('-').all(is_word)
}

/// Fails with `detail` unless the course `is_fine`.
///
/// # Errors
///
/// `INVALID_COURSE`.
pub fn require(is_fine: bool, detail: &str) -> Result<(), AppError> {
    if is_fine {
        Ok(())
    } else {
        Err(AppError::invalid_input("INVALID_COURSE", detail))
    }
}

/// The languages that have a text.
pub(crate) fn filled(text: &LocalizedText) -> impl Iterator<Item = &str> {
    let both = [text.en.as_deref(), text.vi.as_deref()];
    both.into_iter()
        .flatten()
        .filter(|text| !text.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn english(text: &str) -> LocalizedText {
        LocalizedText {
            en: Some(text.to_owned()),
            vi: None,
        }
    }

    #[test]
    fn a_slug_fits_into_an_address() {
        for good in ["rust", "abc", "learn-rust-2", &"a".repeat(100)] {
            assert!(is_slug(good), "{good}");
        }
        for bad in [
            "",
            "ab",
            "C-sharp",
            "c/c++ basics",
            "what-is-ai?",
            "a.b.c",
            "-abc",
            "abc-",
            "a--b",
            "học-rust",
            &"a".repeat(101),
        ] {
            assert!(!is_slug(bad), "{bad}");
        }
    }

    #[test]
    fn only_documents_of_the_editor_are_descriptions() {
        for good in ["", " ", r#"{"type":"doc","content":[]}"#] {
            assert!(check_document(&english(good)).is_ok(), "{good}");
        }
        for bad in ["Khoa hoc co ban", "{}", "[]", "1", r#"{"type":"text"}"#] {
            let error = check_document(&english(bad)).unwrap_err();
            assert_eq!(error.code, "INVALID_COURSE", "{bad}");
        }
    }

    #[test]
    fn a_title_counts_characters_and_not_bytes() {
        assert!(check_title(&english(&"ế".repeat(100))).is_ok());
        assert!(check_title(&english("")).is_ok());
        for bad in ["ab", " ab ", &"a".repeat(101)] {
            assert!(check_title(&english(bad)).is_err(), "{bad}");
        }
    }
}
