use url::{Host, Url};

pub fn internal_page(value: &str) -> bool {
    (cfg!(target_os = "windows") && matches!(value, "nexora://passwords" | "nexora://extensions"))
        || matches!(
            value,
            "nexora://home"
                | "nexora://bookmarks"
                | "nexora://downloads"
                | "nexora://history"
                | "nexora://settings"
                | "nexora://about"
                | "nexora://help"
                | "nexora://shortcuts"
                | "nexora://source"
        )
}

pub fn is_web_url(value: &str) -> bool {
    Url::parse(value).is_ok_and(|url| {
        matches!(url.scheme(), "http" | "https")
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none()
    })
}

fn local_host(url: &Url) -> bool {
    match url.host() {
        Some(Host::Ipv4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        Some(Host::Ipv6(ip)) => {
            ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
        }
        Some(Host::Domain(name)) => {
            name == "localhost" || name.ends_with(".localhost") || name.ends_with(".local")
        }
        _ => false,
    }
}

pub fn enforce_https(value: &str, https_only: bool) -> Option<String> {
    let mut url = Url::parse(value).ok()?;
    if !is_web_url(value) {
        return None;
    }
    if https_only && url.scheme() == "http" && !local_host(&url) {
        url.set_scheme("https").ok()?;
    }
    Some(url.into())
}

pub fn resolve_input(input: &str, engine: &str) -> Option<String> {
    let input = input.trim();
    if input.is_empty() || input.chars().any(char::is_control) {
        return None;
    }
    if internal_page(input) {
        return Some(input.into());
    }
    if is_web_url(input) {
        return Some(Url::parse(input).ok()?.into());
    }
    let head = input.split(['/', '?', '#']).next()?;
    if !head.contains(char::is_whitespace) && !head.contains('@') && !input.contains("://") {
        if let Ok(mut url) = Url::parse(&format!("https://{input}")) {
            if local_host(&url) || head.contains('.') || head.starts_with('[') || head.contains(':')
            {
                if local_host(&url) {
                    url.set_scheme("http").ok()?;
                }
                return Some(url.into());
            }
        }
    }
    if input.contains("://")
        || Url::parse(input).is_ok()
        || input.starts_with("//")
        || input.starts_with("\\\\")
        || (!head.contains(' ') && (head.contains(':') || head.starts_with('[')))
    {
        return None;
    }
    let provider = match engine {
        "duckduckgo" => "https://duckduckgo.com/",
        "brave" => "https://search.brave.com/search",
        "bing" => "https://www.bing.com/search",
        _ => "https://www.google.com/search",
    };
    let mut url = Url::parse(provider).ok()?;
    url.query_pairs_mut().append_pair("q", input);
    Some(url.into())
}

pub fn allow_suggestions(query: &str, opted_in: bool, private: bool) -> bool {
    opted_in
        && !private
        && (3..=96).contains(&query.chars().count())
        && query
            .chars()
            .all(|c| c.is_alphabetic() || c == ' ' || c == '-')
        && !query.trim().eq_ignore_ascii_case("localhost")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_addresses_without_searching() {
        for (input, expected) in [
            (" localhost:3000/a ", "http://localhost:3000/a"),
            ("[::1]:8080", "http://[::1]:8080/"),
            ("192.168.1.1", "http://192.168.1.1/"),
            ("docs.rs/test", "https://docs.rs/test"),
            ("example.org:443", "https://example.org/"),
            ("https://localhost:3000", "https://localhost:3000/"),
            ("nexora://bookmarks", "nexora://bookmarks"),
        ] {
            assert_eq!(resolve_input(input, "bing").as_deref(), Some(expected));
        }
    }

    #[test]
    fn web_addresses_with_embedded_credentials_are_rejected() {
        for address in [
            "https://user@example.org/",
            "https://user:password@example.org/",
            "http://:password@example.org/",
        ] {
            assert!(!is_web_url(address));
            assert!(resolve_input(address, "google").is_none());
        }
    }

    #[test]
    fn handles_search_and_rejects_unknown_schemes() {
        for (engine, host) in [
            ("google", "www.google.com"),
            ("duckduckgo", "duckduckgo.com"),
            ("bing", "www.bing.com"),
            ("brave", "search.brave.com"),
        ] {
            let parsed = Url::parse(&resolve_input("Rust & C++ 🦀", engine).unwrap()).unwrap();
            assert_eq!(parsed.host_str(), Some(host));
            assert_eq!(parsed.query_pairs().next().unwrap().1, "Rust & C++ 🦀");
        }
        for input in [
            "",
            "javascript:alert(1)",
            "data:text/html,foo",
            "file:///demo",
            "nexora://bogus",
            "localhost:oops",
            "http://",
        ] {
            assert_eq!(resolve_input(input, "google"), None, "{input}");
        }
    }

    #[test]
    fn online_suggestions_require_opt_in_and_plain_text() {
        assert!(!allow_suggestions("rust", false, false));
        assert!(!allow_suggestions("rust", true, true));
        for text in [
            "https://example.com",
            "me@example.com",
            "localhost",
            "a/b",
            "my.secret",
            "123456",
        ] {
            assert!(!allow_suggestions(text, true, false));
        }
        assert!(allow_suggestions("belajar rust", true, false));
    }

    #[test]
    fn https_only_allows_local_development() {
        assert_eq!(
            enforce_https("http://example.org", true).as_deref(),
            Some("https://example.org/")
        );
        assert_eq!(
            enforce_https("http://localhost:8000", true).as_deref(),
            Some("http://localhost:8000/")
        );
        assert_eq!(
            enforce_https("http://example.org", false).as_deref(),
            Some("http://example.org/")
        );
    }
}
