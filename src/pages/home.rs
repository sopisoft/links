use maud::{Html, html};

use super::i18n::{Lang, description};

pub(super) fn render(lang: Lang) -> Html {
    html! {
        section class="hero" aria-labelledby="intro-title" {
            div class="hero-copy" {
                h1 id="intro-title" {
                    "sopi"
                    span { "." }
                }
            }
        }
        section class="links-section" aria-labelledby="links-title" {
            h2 id="links-title" { "Links" }
            ul class="link-grid" {
                @for link in crate::links::published() {
                    li class="service-row" {
                        a class="service-card" href=(link.path) {
                            img src=(format!("/img/{}.png?v=2", link.id.as_str()))
                                alt=""
                                width="28"
                                height="28"
                                loading="lazy";
                            div {
                                strong { (link.text) }
                                small { (link.handle) }
                                p { (description(lang, link.id)) }
                            }
                            span class="arrow" aria-hidden="true" { "→" }
                        }
                        @let external_label = if lang == Lang::Ja {
                            format!(
                                "{}のプロフィールを開く（新しいタブ）",
                                link.text,
                            )
                        } else {
                            format!("Open {} profile (new tab)", link.text)
                        };
                        a   class="service-external"
                            href=(link.href)
                            target="_blank"
                            rel="noreferrer"
                            aria-label=(&external_label)
                            title=(&external_label)
                        {
                            span aria-hidden="true" { "↗" }
                        }
                    }
                }
            }
        }
    }
}
