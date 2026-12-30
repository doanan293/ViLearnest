//! Which web addresses belong to us.

use url::Url;

/// Origins that may send requests with a cookie and receive users after a sign-in.
#[derive(Clone, Debug)]
pub struct TrustedOrigins(Vec<String>);

impl TrustedOrigins {
    /// Takes origins such as `https://example.com` or, for an app, `vilearnest://app`.
    #[must_use]
    pub fn new(origins: Vec<String>) -> Self {
        Self(origins)
    }

    /// The origins as text.
    #[must_use]
    pub fn as_slice(&self) -> &[String] {
        &self.0
    }

    /// Whether an `Origin` header names one of them.
    #[must_use]
    pub fn contains(&self, origin: &str) -> bool {
        self.0.iter().any(|trusted| trusted == origin)
    }

    /// Reads an address and returns it only when it leads to one of them.
    #[must_use]
    pub fn accept(&self, address: &str) -> Option<Url> {
        let url = Url::parse(address).ok()?;
        let has_login = !url.username().is_empty() || url.password().is_some();
        (!has_login && self.contains(&origin_of(&url))).then_some(url)
    }
}

/// Browsers give app addresses no origin, so theirs is put together here.
fn origin_of(url: &Url) -> String {
    let origin = url.origin();
    if origin.is_tuple() {
        origin.ascii_serialization()
    } else {
        format!("{}://{}", url.scheme(), url.host_str().unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_addresses_at_a_trusted_origin_are_accepted() {
        let origins =
            TrustedOrigins::new(vec!["https://a.example".into(), "vilearnest://app".into()]);
        for good in [
            "https://a.example/vi?x=1",
            "https://A.example:443/",
            "vilearnest://app/home",
        ] {
            assert!(origins.accept(good).is_some(), "{good}");
        }
        for bad in [
            "https://a.example.evil.com/",
            "https://a.example@evil.com/",
            "https://user@a.example/",
            "http://a.example/",
            "https://a.example:8443/",
            "//evil.com",
            "/vi",
            "javascript:alert(1)",
            "vilearnest://other",
            "",
        ] {
            assert!(origins.accept(bad).is_none(), "{bad}");
        }
    }
}
