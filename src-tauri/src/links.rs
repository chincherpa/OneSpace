//! Web links (http/https URLs) stored in a space next to files and folders.
//! Pure helpers: validation, display and parsing of what browsers put into a drag.

use serde::{Deserialize, Serialize};

/// A link as dropped from a browser: the URL and, if the browser provided one, the page title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebLink {
    pub url: String,
    #[serde(default)]
    pub title: Option<String>,
}

/// The trimmed URL if it is an http(s) link without whitespace, else `None`.
/// Other schemes (file:, javascript:, …) are rejected so a stored link can only ever open a web page.
pub fn web_url(s: &str) -> Option<String> {
    let s = s.trim_end_matches('\0').trim();
    let lower = s.to_ascii_lowercase();
    let rest = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://"))?;
    if rest.is_empty() || rest.starts_with('/') || s.chars().any(char::is_whitespace) {
        return None;
    }
    Some(s.to_string())
}

pub fn is_web_url(s: &str) -> bool {
    web_url(s).is_some()
}

/// `https://www.example.com:8080/a?b` → `example.com:8080`.
pub fn host(url: &str) -> String {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    let host = host.strip_prefix("www.").unwrap_or(host);
    host.to_lowercase()
}

/// Firefox's `text/x-moz-url`: alternating lines of URL and title, one pair per link.
pub fn parse_moz_url(s: &str) -> Vec<WebLink> {
    let lines: Vec<&str> = s.trim_end_matches('\0').split('\n').map(|l| l.trim_end_matches('\r')).collect();
    lines
        .chunks(2)
        .filter_map(|pair| {
            let url = web_url(pair[0])?;
            let title = pair.get(1).and_then(|t| clean_title(t));
            Some(WebLink { url, title })
        })
        .collect()
}

/// Plain text: every line that is a web URL. A title is used only for a single link.
pub fn links_from_text(s: &str, title: Option<String>) -> Vec<WebLink> {
    let urls: Vec<String> = s.lines().filter_map(web_url).collect();
    let title = if urls.len() == 1 { title } else { None };
    urls.into_iter().map(|url| WebLink { url, title: title.clone() }).collect()
}

/// Chromium-based browsers name the virtual file of a dragged link after the page, e.g. `Rechnung 2026.url`.
pub fn title_from_file_name(name: &str) -> Option<String> {
    let name = name.trim_end_matches('\0').trim();
    let stem = match name.len().checked_sub(4) {
        Some(i) if name.is_char_boundary(i) && name[i..].eq_ignore_ascii_case(".url") => &name[..i],
        _ => name,
    };
    clean_title(stem)
}

fn clean_title(t: &str) -> Option<String> {
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    // A "title" that is just the URL again adds nothing.
    (!t.is_empty() && !is_web_url(&t)).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_http_links_are_accepted() {
        assert_eq!(web_url("  https://example.com/a?b=1 \0").as_deref(), Some("https://example.com/a?b=1"));
        assert_eq!(web_url("HTTP://Example.com").as_deref(), Some("HTTP://Example.com"));
        assert!(web_url("https://").is_none());
        assert!(web_url("https:///x").is_none());
        assert!(web_url("file:///C:/x.txt").is_none());
        assert!(web_url("javascript:alert(1)").is_none());
        assert!(web_url("C:\\Users\\a.pdf").is_none());
        assert!(web_url("https://example.com/a b").is_none());
    }

    #[test]
    fn host_for_display() {
        assert_eq!(host("https://www.Example.com:8080/a?b#c"), "example.com:8080");
        assert_eq!(host("http://user:pw@intranet/x"), "intranet");
        assert_eq!(host("https://docs.rs"), "docs.rs");
    }

    #[test]
    fn moz_url_pairs() {
        let v = parse_moz_url("https://a.de/\nSeite A\nhttps://b.de/\n\0");
        assert_eq!(
            v,
            vec![
                WebLink { url: "https://a.de/".into(), title: Some("Seite A".into()) },
                WebLink { url: "https://b.de/".into(), title: None },
            ]
        );
    }

    #[test]
    fn text_and_file_names() {
        assert_eq!(links_from_text("kein Link", None), vec![]);
        assert_eq!(
            links_from_text("https://a.de\r\nhttps://b.de", Some("T".into())).iter().map(|l| l.title.clone()).collect::<Vec<_>>(),
            vec![None, None]
        );
        assert_eq!(title_from_file_name("Rechnung 2026.URL\0").as_deref(), Some("Rechnung 2026"));
        assert_eq!(title_from_file_name(".url"), None);
        assert_eq!(title_from_file_name("https://a.de.url"), None);
    }
}
