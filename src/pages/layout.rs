use maud::{DOCTYPE, Html, html};

use super::{copy, i18n::Lang};

const STYLES: &str = "/assets/styles.css";

#[derive(Clone, Copy)]
pub enum Navigation {
    Home,
    Settings,
    Other,
}

pub fn render(
    lang: Lang,
    og_image: &str,
    title: &str,
    navigation: Navigation,
    body: Html,
) -> String {
    html! {
        (DOCTYPE)
        html lang=(lang.tag()) {
            head { (page_head(title, og_image)) }
            body {
                header class="site-header" {
                    a class="brand" href="/" { "sopi.dev" }
                    nav aria-label=(copy(lang, "Main navigation", "メインナビゲーション")) {
                        a   href="/"
                            data-replace-navigation[matches!(navigation, Navigation::Settings)]
                            aria-current=[(matches!(navigation, Navigation::Home)).then_some("page")]
                        { (copy(lang, "Home", "ホーム")) }
                        a   href=(if matches!(navigation, Navigation::Settings) { "/" } else { "/settings" })
                            data-settings-toggle
                            data-replace-navigation
                            aria-current=[
                                (matches!(navigation, Navigation::Settings))
                                    .then_some("page")
                            ]
                        { (copy(lang, "Settings", "設定")) }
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

fn page_head(page_title: &str, og_image: &str) -> Html {
    html! {
        meta charset="UTF-8";
        meta name="viewport" content="width=device-width, initial-scale=1.0, viewport-fit=cover";
        meta name="description" content=(page_title);
        meta property="og:title" content=(page_title);
        meta property="og:description" content=(page_title);
        meta property="og:image" content=(og_image);
        meta property="og:image:type" content="image/png";
        meta property="og:image:width" content=(crate::media::assets::OGP_WIDTH);
        meta property="og:image:height" content=(crate::media::assets::OGP_HEIGHT);
        meta property="og:image:alt" content="sopi.dev — Links";
        meta property="og:type" content="website";
        meta name="twitter:card" content="summary_large_image";
        meta name="twitter:title" content=(page_title);
        meta name="twitter:description" content=(page_title);
        meta name="twitter:image" content=(og_image);
        meta name="twitter:image:alt" content="sopi.dev — Links";
        link rel="icon" type="image/png" href="/icon.png";
        link rel="apple-touch-icon" href="/icon.png";
        @if let Some(entry) = crate::server::assets::ENTRY {
            @for file in crate::server::assets::STYLES {
                link rel="stylesheet" href=(format!("/assets/app/{file}"));
            }
            script type="module" blocking="render" src=(format!("/assets/app/{entry}")) {}
        } @else {
            link rel="stylesheet" href=(STYLES);
        }
        title { (page_title) }
    }
}

pub const fn styles_css() -> &'static str {
    concat!(
        include_str!("../web/styles/base.css"),
        include_str!("../web/styles/home.css"),
        include_str!("../web/styles/services.css"),
        include_str!("../web/styles/heatmap.css"),
        include_str!("../web/styles/genres.css"),
        include_str!("../web/styles/stats.css"),
    )
}

pub fn loading(endpoint: &str, lang: Lang) -> Html {
    html! {
        div data-page-fragment=(endpoint) {
            div class="page-loading" data-loading hidden {
                p class="visually-hidden" role="status" { (copy(lang, "Loading content", "読み込み中")) }
                div class="page-skeleton" aria-hidden="true" {
                    div {}
                    div {}
                    div {}
                }
            }
            div class="page-load-error" data-load-error hidden {
                p role="status" {
                    ({
                        copy(
                            lang,
                            "Could not load this content.",
                            "内容を読み込めませんでした。",
                        )
                    })
                }
                a href="" { (copy(lang, "Retry", "再試行")) }
            }
            noscript {
                p class="notice" {
                    ({
                        copy(
                            lang,
                            "JavaScript is required to load this content.",
                            "この内容の表示にはJavaScriptが必要です。",
                        )
                    })
                }
            }
        }
    }
}
