#[cfg(any(test, target_arch = "wasm32", target_os = "windows"))]
use url::Url;

use crate::{
    error::{DeepLinksError, ErrorKind},
    platform,
};

#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) const PARAM: &str = "nsh-deep-link";

pub fn register_web_scheme(scheme: &str) -> Result<(), DeepLinksError> {
    let letters = scheme.strip_prefix("web+").unwrap_or_default();
    if letters.is_empty() || !letters.bytes().all(|b| b.is_ascii_lowercase()) {
        return Err(DeepLinksError::new(ErrorKind::InvalidArgument)
            .with_detail("a web scheme is `web+` and then lowercase letters"));
    }
    platform::register_web_scheme(scheme)
}

#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn embedded_link(page: String) -> String {
    let link = Url::parse(&page)
        .ok()
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .and_then(|url| {
            url.query_pairs()
                .find(|(name, value)| name == PARAM && value.starts_with("web+"))
                .map(|(_, value)| value.into_owned())
        });
    link.unwrap_or(page)
}

#[cfg(any(test, target_os = "windows"))]
pub(crate) fn web_links(args: &[String]) -> impl Iterator<Item = String> {
    args.iter()
        .filter(|arg| {
            arg.len() <= crate::MAX_URL_LEN
                && Url::parse(arg).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
        })
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_opened_for_a_web_scheme_link_is_that_link() {
        let page = "https://example.com/app/?nsh-deep-link=web%2Bshop%3A%2F%2Forders%2F7";
        assert_eq!(embedded_link(page.to_owned()), "web+shop://orders/7");
        for page in [
            "https://example.com/?nsh-deep-link=myapp%3A%2F%2Forders",
            "https://example.com/?nsh-deep-link=https%3A%2F%2Fevil.example",
            "https://example.com/?nsh-deep-link=javascript%3Aalert(1)",
            "https://example.com/orders/7",
            "myapp://open?nsh-deep-link=web%2Bshop%3Ax",
        ] {
            assert_eq!(embedded_link(page.to_owned()), page);
        }
    }

    #[test]
    fn only_web_links_are_taken_from_a_command_line() {
        let args = [
            "--flag",
            "C:\\file.txt",
            "myapp://open",
            "https://example.com/orders/7",
            "HTTP://example.com/a",
        ]
        .map(str::to_owned);
        assert_eq!(
            web_links(&args).collect::<Vec<_>>(),
            ["https://example.com/orders/7", "HTTP://example.com/a"]
        );
    }

    #[test]
    fn a_web_scheme_is_web_plus_lowercase_letters() {
        for scheme in ["myapp", "web+", "web+Shop", "web+a1", "http"] {
            let error = register_web_scheme(scheme).unwrap_err();
            assert_eq!(error.code(), "ERR_DEEP_LINKS_INVALID_ARGUMENT", "{scheme}");
        }
        assert_eq!(
            register_web_scheme("web+shop").unwrap_err().code(),
            "ERR_DEEP_LINKS_UNSUPPORTED_PLATFORM"
        );
    }
}
