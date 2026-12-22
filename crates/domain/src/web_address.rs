use common::error::as_param;
use url::Url;

use crate::{DomainError, ErrorKind};

/// `http` or `https`, with a host. Kept as it was written, so what is read is
/// what was sent; one with letters outside ASCII is kept percent-encoded,
/// because it has to fit in a `Location` header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebAddress(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum WebAddressError {
    #[error("an address is required")]
    Required,
    #[error("the address can have at most {max} characters", max = WebAddress::MAX_CHARS)]
    TooLong,
    #[error("the address must start with http:// or https://")]
    Invalid,
}

impl WebAddress {
    pub const MAX_CHARS: usize = 2048;

    pub fn new(raw: &str) -> Result<Self, WebAddressError> {
        let written = raw.trim();
        if written.is_empty() {
            return Err(WebAddressError::Required);
        }
        let url = Url::parse(written).map_err(|_| WebAddressError::Invalid)?;
        // `http:example.org` parses too; it is a typo, not an address.
        let is_web = ["http://", "https://"].iter().any(|scheme| {
            written
                .get(..scheme.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
        });
        if !is_web || !url.has_host() {
            return Err(WebAddressError::Invalid);
        }
        let address = if written.bytes().all(|b| b.is_ascii_graphic()) {
            written.to_owned()
        } else {
            String::from(url)
        };
        if address.len() > Self::MAX_CHARS {
            return Err(WebAddressError::TooLong);
        }
        Ok(Self(address))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl DomainError for WebAddressError {
    fn slug(&self) -> &'static str {
        match self {
            Self::Required => "web-address-required",
            Self::TooLong => "web-address-too-long",
            Self::Invalid => "web-address-invalid",
        }
    }

    fn params(&self) -> Vec<(&'static str, i64)> {
        match self {
            Self::TooLong => vec![("max", as_param(WebAddress::MAX_CHARS))],
            _ => vec![],
        }
    }

    fn kind(&self) -> ErrorKind {
        ErrorKind::IncorrectInput
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_kept_as_it_was_written() {
        for address in [
            "https://blog.romanillos.net",
            "HTTPS://Blog.Romanillos.net/Lavadero/?a=b&c#d",
            "http://localhost:8080/x",
        ] {
            let kept = WebAddress::new(&format!(" {address}\n")).unwrap();
            assert_eq!(kept.as_str(), address);
        }
        let peña = WebAddress::new("https://blog.romanillos.net/peña cultural").unwrap();
        assert_eq!(
            peña.as_str(),
            "https://blog.romanillos.net/pe%C3%B1a%20cultural"
        );
    }

    #[test]
    fn anything_that_is_not_the_web_is_refused() {
        assert_eq!(WebAddress::new("  "), Err(WebAddressError::Required));
        for text in [
            "javascript:alert(1)",
            "data:text/html,hola",
            "ftp://example.org",
            "blog.romanillos.net",
            "/lavadero",
            "https://",
            "http:example.org",
            "java\nscript:alert(1)",
        ] {
            assert_eq!(
                WebAddress::new(text),
                Err(WebAddressError::Invalid),
                "{text}"
            );
        }
        let long = |n: usize| format!("https://a.es/{}", "a".repeat(n - 13));
        assert!(WebAddress::new(&long(2048)).is_ok());
        assert_eq!(WebAddress::new(&long(2049)), Err(WebAddressError::TooLong));
    }
}
