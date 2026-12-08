#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

use std::fmt;

use http::{header::LINK, HeaderMap, HeaderValue, Uri};

/// A link could not be represented by this crate's supported header format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkError {
    /// The target was too long or was not a supported HTTP(S) URL or absolute path.
    InvalidTarget,
    /// The relation was not a lowercase registered relation token.
    InvalidRelation,
    /// The title was too long or contained a control or non-ASCII character.
    InvalidTitle,
}

impl fmt::Display for LinkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidTarget => "invalid Link header target",
            Self::InvalidRelation => "invalid Link header relation",
            Self::InvalidTitle => "invalid Link header title",
        })
    }
}

impl std::error::Error for LinkError {}

/// A validated HTTP Link header value such as `</items?page=2>; rel="next"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    target: String,
    relation: String,
    title: Option<String>,
}

impl Link {
    /// Validate a target and registered relation such as `next` or `related`.
    ///
    /// The target can be an absolute HTTP(S) URL without credentials or an
    /// absolute path on the response origin. Supply URI-encoded ASCII.
    pub fn new(target: &str, relation: &str) -> Result<Self, LinkError> {
        if !valid_target(target) {
            return Err(LinkError::InvalidTarget);
        }
        if relation.len() > 64
            || !relation.starts_with(|character: char| character.is_ascii_lowercase())
            || !relation.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'-')
            })
        {
            return Err(LinkError::InvalidRelation);
        }
        Ok(Self {
            target: target.into(),
            relation: relation.into(),
            title: None,
        })
    }

    /// Add or replace the optional title using up to 256 printable ASCII bytes.
    pub fn with_title(mut self, title: &str) -> Result<Self, LinkError> {
        if title.len() > 256 || !title.bytes().all(|byte| (b' '..=b'~').contains(&byte)) {
            return Err(LinkError::InvalidTitle);
        }
        self.title = Some(title.into());
        Ok(self)
    }

    /// Create a complete value for a single Link header field.
    pub fn header_value(&self) -> HeaderValue {
        let mut value = format!("<{}>; rel=\"{}\"", self.target, self.relation);
        if let Some(title) = &self.title {
            value.push_str("; title=\"");
            for character in title.chars() {
                if matches!(character, '"' | '\\') {
                    value.push('\\');
                }
                value.push(character);
            }
            value.push('"');
        }
        HeaderValue::try_from(value).expect("validated Link fields are printable ASCII")
    }

    /// Append a link without replacing any existing Link header fields.
    pub fn append_to(&self, headers: &mut HeaderMap) {
        headers.append(LINK, self.header_value());
    }
}

fn valid_target(target: &str) -> bool {
    if target.is_empty() || target.len() > 2_048 || target.matches('#').count() > 1 {
        return false;
    }
    let bytes = target.as_bytes();
    for (index, byte) in bytes.iter().copied().enumerate() {
        if !(byte.is_ascii_alphanumeric() || b"-._~:/?#[]@!$&'()*+,;=%".contains(&byte)) {
            return false;
        }
        if byte == b'%'
            && !bytes
                .get(index + 1..index + 3)
                .is_some_and(|escape| escape.iter().all(u8::is_ascii_hexdigit))
        {
            return false;
        }
    }

    let uri = target.split('#').next().unwrap_or_default();
    if uri.starts_with('/') {
        return !uri.starts_with("//") && uri.parse::<Uri>().is_ok();
    }
    let Ok(uri) = uri.parse::<Uri>() else {
        return false;
    };
    matches!(uri.scheme_str(), Some("http" | "https"))
        && uri.authority().is_some_and(|authority| {
            !authority.host().is_empty() && !authority.as_str().contains('@')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appends_pagination_and_related_links_in_order() {
        let mut headers = HeaderMap::new();
        Link::new("/items?page=2#list", "next")
            .unwrap()
            .append_to(&mut headers);
        Link::new("https://example.com/help?a=1,b=2", "related")
            .unwrap()
            .append_to(&mut headers);

        let values: Vec<_> = headers
            .get_all(LINK)
            .iter()
            .map(|value| value.to_str().unwrap())
            .collect();
        assert_eq!(
            values,
            [
                "</items?page=2#list>; rel=\"next\"",
                "<https://example.com/help?a=1,b=2>; rel=\"related\"",
            ]
        );
    }

    #[test]
    fn escapes_quotes_and_backslashes_in_titles() {
        let link = Link::new("/docs", "related")
            .unwrap()
            .with_title(r#"Docs for "sales\orders", v1"#)
            .unwrap();
        assert_eq!(
            link.header_value(),
            r#"</docs>; rel="related"; title="Docs for \"sales\\orders\", v1""#
        );
    }

    #[test]
    fn rejects_unsupported_targets_and_invalid_uri_escapes() {
        for target in [
            "//other.example/orders",
            "ftp://example.com/orders",
            "https://alice:secret@example.com/orders",
            "/items?x=bad%0",
            "/items?x=bad%zz",
            "/items>;rel=next",
            r"/\other.example/items",
            "/items#this#that",
            "https://",
        ] {
            assert_eq!(
                Link::new(target, "next"),
                Err(LinkError::InvalidTarget),
                "{target}"
            );
        }
        assert!(Link::new("/items?x=good%20value", "next").is_ok());
    }

    #[test]
    fn rejects_relation_or_title_that_could_change_header_structure() {
        assert_eq!(
            Link::new("/docs", "next related"),
            Err(LinkError::InvalidRelation)
        );
        assert_eq!(
            Link::new("/docs", "related")
                .unwrap()
                .with_title("bad\r\nvalue"),
            Err(LinkError::InvalidTitle)
        );
    }
}
