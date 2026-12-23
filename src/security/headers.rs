use url::Url;

pub struct PrivacyHeaders;

impl PrivacyHeaders {
    pub fn strip_tracking_params(raw_url: &str) -> String {
        let Ok(mut parsed) = Url::parse(raw_url) else {
            return raw_url.to_string();
        };
        let Some(query) = parsed.query() else {
            return raw_url.to_owned();
        };
        if parsed.query_pairs().any(|(key, _)| {
            let key = key.to_ascii_lowercase();
            key.starts_with("x-amz-")
                || matches!(
                    key.as_str(),
                    "code"
                        | "state"
                        | "token"
                        | "sig"
                        | "signature"
                        | "client_id"
                        | "redirect_uri"
                        | "samlrequest"
                        | "samlresponse"
                        | "relaystate"
                )
        }) {
            return raw_url.to_owned();
        }

        let tracking_params = [
            "utm_source",
            "utm_medium",
            "utm_campaign",
            "utm_term",
            "utm_content",
            "fbclid",
            "gclid",
            "dclid",
            "msclkid",
            "mc_eid",
            "zanpid",
            "igshid",
            "_hsenc",
            "_hsmi",
        ];

        let youtube = parsed.host_str().is_some_and(|host| {
            host == "youtube.com" || host.ends_with(".youtube.com") || host == "youtu.be"
        });
        let mut removed = false;
        let kept: Vec<_> = query
            .split('&')
            .filter(|part| {
                let key = url::form_urlencoded::parse(part.as_bytes())
                    .next()
                    .map(|(key, _)| key);
                let tracking = key
                    .as_deref()
                    .is_some_and(|key| tracking_params.contains(&key) || (youtube && key == "si"));
                removed |= tracking;
                !tracking
            })
            .collect();
        if !removed {
            return raw_url.to_owned();
        }
        let filtered = kept.join("&");
        if filtered.is_empty() {
            parsed.set_query(None);
        } else {
            parsed.set_query(Some(&filtered));
        }

        parsed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_tracking_parameters() {
        let dirty_url = "https://example.com/product?id=42&utm_source=newsletter&utm_medium=email&fbclid=123456789";
        let cleaned = PrivacyHeaders::strip_tracking_params(dirty_url);
        assert_eq!(cleaned, "https://example.com/product?id=42");

        let clean_url = "https://github.com/Dardcor/Nexora";
        assert_eq!(PrivacyHeaders::strip_tracking_params(clean_url), clean_url);
    }

    #[test]
    fn preserves_signed_and_authentication_urls() {
        for url in [
            "https://example.org/callback?state=a%2Fb%20c&code=abc%2B123&utm_source=mail",
            "https://example.org/file?X-Amz-Signature=abc%2Fdef&utm_source=mail",
            "https://example.org/path?value=a%20b",
            "https://example.org/path?si=required",
        ] {
            assert_eq!(PrivacyHeaders::strip_tracking_params(url), url);
        }
        assert_eq!(
            PrivacyHeaders::strip_tracking_params(
                "https://example.org/?value=a%20b&utm_source=mail"
            ),
            "https://example.org/?value=a%20b"
        );
    }
}
