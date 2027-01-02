use regex::{Captures, Regex};
use std::sync::LazyLock;

static TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<title\b[^>]*>(.*?)</title\s*>").unwrap());
static REMOVE: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        "head", "script", "style", "nav", "header", "footer", "aside", "iframe", "noscript",
        "template",
    ]
    .into_iter()
    .map(|tag| Regex::new(&format!(r"(?is)<{tag}\b[^>]*>.*?</{tag}\s*>")).unwrap())
    .collect()
});
static ARTICLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<(?:article|main)\b[^>]*>(.*?)</(?:article|main)\s*>").unwrap()
});
static PARAGRAPH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<(?:p|h[1-6]|li|blockquote)\b[^>]*>(.*?)</(?:p|h[1-6]|li|blockquote)\s*>")
        .unwrap()
});
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<[^>]*>").unwrap());
static ENTITY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&(#x[0-9a-fA-F]+|#[0-9]+|amp|lt|gt|quot|apos|nbsp);").unwrap());

#[derive(Clone, Debug)]
pub struct ReaderArticle {
    pub title: String,
    pub source: String,
    pub paragraphs: Vec<String>,
}

pub struct NanoReader;

impl NanoReader {
    pub fn extract(html: &str, source: &str) -> Option<ReaderArticle> {
        if html.len() > 2_000_000 || !crate::navigation::is_web_url(source) {
            return None;
        }
        let title = TITLE
            .captures(html)
            .and_then(|c| c.get(1))
            .map_or_else(|| source.to_owned(), |m| text(m.as_str()));
        let mut cleaned = html.to_owned();
        for pattern in REMOVE.iter() {
            if pattern.is_match(&cleaned) {
                cleaned = pattern.replace_all(&cleaned, "").into_owned();
            }
        }
        let article = ARTICLE
            .captures(&cleaned)
            .and_then(|c| c.get(1))
            .map_or(cleaned.as_str(), |m| m.as_str());
        let mut paragraphs: Vec<String> = PARAGRAPH
            .captures_iter(article)
            .filter_map(|c| c.get(1))
            .map(|m| text(m.as_str()))
            .filter(|s| !s.is_empty())
            .collect();
        if paragraphs.is_empty() {
            let body = text(article);
            if !body.is_empty() {
                paragraphs.push(body);
            }
        }
        (!paragraphs.is_empty()).then(|| ReaderArticle {
            title,
            source: source.to_owned(),
            paragraphs,
        })
    }
}

fn text(input: &str) -> String {
    let untagged = TAG.replace_all(input, " ");
    let decoded = ENTITY.replace_all(&untagged, |caps: &Captures<'_>| {
        let name = &caps[1];
        let value = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            _ => name
                .strip_prefix("#x")
                .and_then(|n| u32::from_str_radix(n, 16).ok())
                .or_else(|| name.strip_prefix('#').and_then(|n| n.parse().ok()))
                .and_then(char::from_u32),
        };
        value.unwrap_or('\u{fffd}').to_string()
    });
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reader_extracts_text_without_scripts_or_navigation() {
        let html = "<html><head><title>Rust &amp; Web</title><script>alert('track');</script></head><body><header>Home</header><article><p>Safe <b>text</b>.</p><p>Second &#x26; third.</p></article><footer>Footer</footer></body></html>";
        let article = NanoReader::extract(html, "https://example.com/rust").unwrap();
        assert_eq!(article.title, "Rust & Web");
        assert_eq!(article.paragraphs.len(), 2);
        assert!(article.paragraphs[0].contains("Safe"));
        let body = article.paragraphs.join(" ");
        assert!(!body.contains("alert('track')"));
        assert!(!body.contains("Home"));
        assert!(!body.contains("<script>"));
        assert!(body.contains('&'));
        let nested =
            "<main><header><script>private()</script>Header text</header><p>Article</p></main>";
        let article = NanoReader::extract(nested, "https://example.com/").unwrap();
        assert_eq!(article.paragraphs, ["Article"]);
        assert!(NanoReader::extract(html, "file:///private").is_none());
        assert!(NanoReader::extract(&"x".repeat(2_000_001), "https://example.com/").is_none());
    }
}
