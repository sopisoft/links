pub mod annict_stats;
pub mod annict_tabs;
mod charts;
pub mod genres;
mod heatmap;
mod home;
pub mod i18n;
pub mod layout;
pub mod service;
mod settings;

use axum::http::{HeaderMap, uri::Authority};
use maud::{Html, html};

use i18n::{Lang, detect_lang, preferred_language};

#[derive(Clone, Debug, PartialEq)]
pub struct PageData {
    pub lang: Lang,
    pub preferred_lang: Option<Lang>,
    pub og_image: String,
}

impl PageData {
    pub fn from_headers(headers: &HeaderMap) -> Self {
        let preferred_lang = preferred_language(headers);
        let lang = preferred_lang.unwrap_or_else(|| detect_lang(headers));
        let og_image = og_image_from_headers(headers);
        Self {
            lang,
            preferred_lang,
            og_image,
        }
    }

    pub fn has_language_preference(&self) -> bool {
        self.preferred_lang.is_some()
    }
}

pub const fn copy<'a>(lang: Lang, en: &'a str, ja: &'a str) -> &'a str {
    match lang {
        Lang::En => en,
        Lang::Ja => ja,
    }
}

pub(crate) fn back_link(lang: Lang) -> Html {
    html! {
        a class="back" href="/" {
            span aria-hidden="true" { "←" }
            (copy(lang, "All links", "リンク一覧"))
        }
    }
}

pub fn render_home(lang: Lang) -> Html {
    home::render(lang)
}

pub fn render_settings(lang: Lang, preferred_lang: Option<Lang>) -> Html {
    settings::render(lang, preferred_lang)
}

fn og_image_from_headers(headers: &HeaderMap) -> String {
    let host = headers
        .get("host")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<Authority>().ok());
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim())
        .filter(|value| *value == "http" || *value == "https")
        .unwrap_or("https");
    match host {
        Some(host) => format!("{proto}://{host}{}", crate::media::assets::OGP_PATH),
        None => crate::media::assets::OGP_PATH.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{detect_lang, og_image_from_headers};
    use axum::http::{HeaderMap, HeaderValue};

    use crate::pages::i18n::Lang;

    #[test]
    fn detect_lang_honors_quality() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "accept-language",
            HeaderValue::from_static("en-US;q=0.4,ja;q=0.9"),
        );
        assert_eq!(detect_lang(&headers), Lang::Ja);
    }

    #[test]
    fn og_image_uses_proxy_headers() {
        let mut headers = HeaderMap::new();
        headers.insert("host", HeaderValue::from_static("example.com"));
        headers.insert("x-forwarded-proto", HeaderValue::from_static("http"));
        assert_eq!(
            og_image_from_headers(&headers),
            "http://example.com/ogp.png?v=2"
        );
    }
}
