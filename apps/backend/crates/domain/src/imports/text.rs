//! Texts of prepared courses.

use serde_json::{Value, json};

use crate::locale::LocalizedText;

/// Titles of one series all begin with this, a number and a dash.
const SERIES: [&str; 3] = ["openai", "codex", "tutorial"];
const LARGEST_HEADING: usize = 3;

/// Numbers a lesson in each language that it has a title in.
#[must_use]
pub fn lesson_title(title: &LocalizedText, position: i32) -> LocalizedText {
    let numbered = |word: &str, title: &Option<String>| {
        let title = title.as_deref().filter(|title| !title.is_empty())?;
        Some(format!("{word} {position}: {}", clean_title(title)))
    };
    LocalizedText {
        en: numbered("Lesson", &title.en),
        vi: numbered("Bài", &title.vi),
    }
}

fn clean_title(title: &str) -> String {
    let title = title.trim();
    let title = match title.split_once(" - ") {
        Some((series, rest)) if is_series(series) => rest.trim_start(),
        _ => title,
    };
    let mut letters = title.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

fn is_series(text: &str) -> bool {
    let mut words = text.split_whitespace();
    let is_named = SERIES.iter().all(|name| {
        words
            .next()
            .is_some_and(|word| word.eq_ignore_ascii_case(name))
    });
    let number = words.next().and_then(|word| word.strip_prefix('#'));
    is_named && number.is_some_and(|number| number.parse::<u32>().is_ok()) && words.next().is_none()
}

/// Turns a simple Markdown text, without its first title, into a document of the editor. It knows
/// headings, lists and paragraphs, which is all that prepared courses contain.
#[must_use]
pub fn markdown_to_document(markdown: &str) -> String {
    let markdown = markdown.replace("\r\n", "\n");
    let title = markdown.lines().find(|line| line.starts_with("# "));
    let body = match title {
        Some(title) => markdown.replacen(title, "", 1),
        None => markdown,
    };
    let mut nodes: Vec<Value> = Vec::new();
    for block in body.split("\n\n").map(str::trim) {
        nodes.extend(
            block
                .lines()
                .filter_map(|line| heading(line).or_else(|| paragraph(line))),
        );
    }
    if nodes.is_empty() {
        nodes.push(json!({ "type": "paragraph" }));
    }
    json!({ "type": "doc", "content": nodes }).to_string()
}

fn heading(line: &str) -> Option<Value> {
    let (marks, text) = line.split_once(' ')?;
    let is_heading = marks.chars().all(|mark| mark == '#') && marks.len() <= LARGEST_HEADING;
    is_heading.then(|| {
        json!({
            "type": "heading",
            "attrs": { "level": marks.len() },
            "content": [{ "type": "text", "text": text.trim() }],
        })
    })
}

fn paragraph(line: &str) -> Option<Value> {
    let line = line.trim();
    let item = line.strip_prefix("- ").or_else(|| line.strip_prefix("* "));
    let text = item.map_or_else(|| line.to_owned(), |item| format!("• {item}"));
    (!text.is_empty())
        .then(|| json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(en: Option<&str>, vi: Option<&str>) -> LocalizedText {
        LocalizedText {
            en: en.map(str::to_owned),
            vi: vi.map(str::to_owned),
        }
    }

    #[test]
    fn lessons_are_numbered_in_each_language() {
        for (title, position, expected) in [
            (
                text(
                    Some("OpenAI Codex Tutorial #1 - Introduction & Setup"),
                    Some("Giới thiệu & Cài đặt"),
                ),
                1,
                text(
                    Some("Lesson 1: Introduction & Setup"),
                    Some("Bài 1: Giới thiệu & Cài đặt"),
                ),
            ),
            (
                text(Some("what is a perceptron ?"), None),
                3,
                text(Some("Lesson 3: What is a perceptron ?"), None),
            ),
            (
                text(Some("Git - the basics"), Some("")),
                2,
                text(Some("Lesson 2: Git - the basics"), None),
            ),
        ] {
            assert_eq!(lesson_title(&title, position), expected);
        }
    }

    #[test]
    fn markdown_becomes_a_document_without_its_title() {
        let document =
            markdown_to_document("# Title\n\nHello\nyou\n\n## Part\nRight below\n\n- one\n* two\n");
        let texts: Value = serde_json::from_str(&document).unwrap();
        let nodes = texts["content"].as_array().unwrap();
        let seen: Vec<_> = nodes
            .iter()
            .map(|node| {
                let text = node["content"][0]["text"].as_str().unwrap();
                (node["type"].as_str().unwrap(), text)
            })
            .collect();
        let expected = [
            ("paragraph", "Hello"),
            ("paragraph", "you"),
            ("heading", "Part"),
            ("paragraph", "Right below"),
            ("paragraph", "• one"),
            ("paragraph", "• two"),
        ];
        assert_eq!(seen, expected);
        assert_eq!(nodes[2]["attrs"]["level"], 2);
    }

    #[test]
    fn an_empty_text_is_an_empty_document() {
        let empty = r#"{"content":[{"type":"paragraph"}],"type":"doc"}"#;
        assert_eq!(markdown_to_document("# Only a title"), empty);
    }
}
