mod annict_stats;
mod charts;
mod genres;
pub mod i18n;
mod service;

use axum::http::HeaderMap;
use axum::http::uri::Authority;
use maud::{DOCTYPE, Html, html};

use crate::links::{LINKS, Link, LinkId};
use crate::pages::i18n::{Lang, description, preferred_language};

const STYLES: &str = "/assets/styles.css";

#[derive(Clone, Debug, PartialEq)]
pub struct PageData {
    lang: Lang,
    preferred_lang: Option<Lang>,
    og_image: String,
}

impl Default for PageData {
    fn default() -> Self {
        Self {
            lang: Lang::Ja,
            preferred_lang: None,
            og_image: "/ogp.png".to_string(),
        }
    }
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

pub async fn render_page(data: PageData, path: &str) -> String {
    let PageData {
        lang,
        preferred_lang,
        og_image,
    } = data;
    let service = links().find(|link| {
        crate::server::service_path(link.id) == path
            || (link.id == LinkId::Github && path.starts_with("/github/"))
    });
    let page_title = if path == "/annict/stats" {
        format!("{} — sopi.dev", copy(lang, "Watch statistics", "視聴統計"))
    } else if path.starts_with("/annict/genres") {
        format!(
            "{} — sopi.dev",
            copy(lang, "Annict genres", "Annict ジャンル")
        )
    } else if let Some(service) = service {
        format!("{} — sopi.dev", label(service))
    } else if path == "/settings" {
        format!("{} — sopi.dev", copy(lang, "Settings", "設定"))
    } else {
        "sopi.dev".into()
    };
    let body = if path == "/annict/stats" {
        annict_stats::render(lang).await
    } else if path.starts_with("/annict/genres") {
        genres::render(lang, path.strip_prefix("/annict/genres/")).await
    } else if let Some(service) = service {
        service::render(service, lang).await
    } else if path == "/settings" {
        settings(lang, preferred_lang)
    } else {
        home(lang)
    };
    html! {
        (DOCTYPE)
        html lang=(lang.tag()) {
            head { (page_head(&page_title, &og_image)) }
            body {
                header class="site-header" {
                    a class="brand" href="/" { "sopi.dev" }
                    nav aria-label=(copy(lang, "Main navigation", "メインナビゲーション")) {
                        a href="/" aria-current=[(path == "/").then_some("page")] { (copy(lang, "Home", "ホーム")) }
                        a href="/settings" aria-current=[(path == "/settings").then_some("page")] { (copy(lang, "Settings", "設定")) }
                    }
                }
                main { (body) }
                footer class="site-footer" {
                    a class="brand" href="/" { "sopi.dev" }
                    small { "© sopi" }
                }
            }
        }
    }.into_string()
}

pub fn links() -> impl Iterator<Item = &'static Link> {
    LINKS.iter().filter(|link| link.id != LinkId::Bluesky)
}

pub fn label(link: &Link) -> &str {
    if link.id == LinkId::Twitter {
        "X"
    } else {
        link.text
    }
}

pub const fn copy<'a>(lang: Lang, en: &'a str, ja: &'a str) -> &'a str {
    match lang {
        Lang::En => en,
        Lang::Ja => ja,
    }
}

pub const fn styles_css() -> &'static str {
    concat!(
        include_str!("../web/styles/base.css"),
        include_str!("../web/styles/home.css"),
        include_str!("../web/styles/services.css"),
        include_str!("../web/styles/heatmap.css"),
        include_str!("../web/styles/genres.css"),
    )
}

fn page_head(page_title: &str, og_image: &str) -> Html {
    html! {
        meta charset="UTF-8";
        meta name="viewport" content="width=device-width, initial-scale=1.0, viewport-fit=cover";
        meta name="description" content=(page_title);
        meta property="og:title" content=(page_title);
        meta property="og:description" content=(page_title);
        meta property="og:image" content=(og_image);
        meta property="og:type" content="website";
        meta name="twitter:card" content="summary_large_image";
        meta name="twitter:title" content=(page_title);
        meta name="twitter:description" content=(page_title);
        meta name="twitter:image" content=(og_image);
        link rel="icon" type="image/png" href="/icon.png";
        link rel="apple-touch-icon" href="/icon.png";
        @if let Some(entry) = crate::frontend::ENTRY {
            @for file in crate::frontend::STYLES {
                link rel="stylesheet" href=(format!("/assets/app/{file}"));
            }
            script type="module" blocking="render" src=(format!("/assets/app/{entry}")) {}
        } @else {
            link rel="stylesheet" href=(STYLES);
        }
        title { (page_title) }
    }
}

fn home(lang: Lang) -> Html {
    html! {
        section class="hero" aria-labelledby="intro-title" {
            div class="hero-copy" {
                h1 id="intro-title" { "sopi" span { "." } }
            }
        }
        section class="links-section" aria-labelledby="links-title" {
            h2 id="links-title" { "Links" }
            ul class="link-grid" {
                @for link in links() {
                    li class="service-row" {
                        a class="service-card" href=(crate::server::service_path(link.id)) {
                            img src=(format!("/img/{}.png?v=2", link.id.as_str())) alt="" width="28" height="28" loading="lazy";
                            div {
                                strong { (label(link)) }
                                small { (link.handle) }
                                p { (description(lang, link.id)) }
                            }
                            span class="arrow" aria-hidden="true" { "→" }
                        }
                        @let external_label = if lang == Lang::Ja {
                            format!("{}のプロフィールを開く（新しいタブ）", label(link))
                        } else {
                            format!("Open {} profile (new tab)", label(link))
                        };
                        a class="service-external" href=(link.href) target="_blank" rel="noreferrer"
                            aria-label=(&external_label) title=(&external_label) {
                            span aria-hidden="true" { "↗" }
                        }
                    }
                }
            }
        }
    }
}

fn settings(lang: Lang, preferred_lang: Option<Lang>) -> Html {
    html! {
        section class="detail" {
            (back_link(lang))
            h1 { (copy(lang, "Settings", "設定")) }
            fieldset class="theme-choices" {
                legend { (copy(lang, "Appearance", "外観")) }
                label { input type="radio" name="theme" value="system" checked; (copy(lang, "System", "システム")) }
                label { input type="radio" name="theme" value="light"; (copy(lang, "Light", "ライト")) }
                label { input type="radio" name="theme" value="dark"; (copy(lang, "Dark", "ダーク")) }
            }
            form method="post" action="/settings/language" {
                fieldset class="theme-choices language-choices" {
                    legend { (copy(lang, "Language", "言語")) }
                    div class="language-options" {
                        button type="submit" name="language" value="system" aria-pressed=(preferred_lang.is_none()) {
                            (copy(lang, "System", "システム"))
                        }
                        button type="submit" name="language" value="ja" aria-pressed=(preferred_lang == Some(Lang::Ja)) {
                            span lang="ja" { "日本語" }
                        }
                        button type="submit" name="language" value="en" aria-pressed=(preferred_lang == Some(Lang::En)) {
                            span lang="en" { "English" }
                        }
                    }
                }
            }
        }
    }
}

pub(crate) fn back_link(lang: Lang) -> Html {
    html! { a class="back" href="/" { span aria-hidden="true" { "←" } (copy(lang, "All links", "リンク一覧")) } }
}

fn detect_lang(headers: &HeaderMap) -> Lang {
    headers
        .get("accept-language")
        .and_then(|v| v.to_str().ok())
        .map(|raw| {
            raw.split(',')
                .fold((Lang::Ja, 0.0f32), |best, part| {
                    let mut p = part.trim().split(';');
                    let tag = p.next().unwrap_or("").trim();
                    let q = p
                        .find_map(|s| s.strip_prefix("q=").and_then(|s| s.parse::<f32>().ok()))
                        .unwrap_or(1.0);
                    let lang = lang_from_tag(tag);
                    match lang {
                        Some(l) if q > best.1 => (l, q),
                        _ => best,
                    }
                })
                .0
        })
        .unwrap_or(Lang::Ja)
}

fn lang_from_tag(tag: &str) -> Option<Lang> {
    if tag.len() < 2 {
        return None;
    }
    match tag.get(..2)?.to_ascii_lowercase().as_str() {
        "ja" => Some(Lang::Ja),
        "en" => Some(Lang::En),
        _ => None,
    }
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
        Some(host) => format!("{proto}://{host}/ogp.png"),
        None => "/ogp.png".to_string(),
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
            "http://example.com/ogp.png"
        );
    }
}
