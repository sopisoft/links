use maud::{Html, html};

use crate::{
    links::{self, LinkId},
    services::heatmap::{self, Source},
};

use super::{copy, i18n::Lang, service};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Genres,
    Statistics,
}

pub async fn calendar(lang: Lang) -> Html {
    super::heatmap::render(Source::Annict, heatmap::load(Source::Annict).await, lang)
}

pub fn cached_calendar(lang: Lang) -> Option<Html> {
    Some(super::heatmap::render(
        Source::Annict,
        heatmap::cached(Source::Annict)?,
        lang,
    ))
}

pub fn render(
    active: Tab,
    lang: Lang,
    calendar: Html,
    heading: Option<&str>,
    content: Html,
) -> Html {
    let link = links::find(LinkId::Annict);
    let tabs = [
        (Tab::Overview, "/annict", copy(lang, "Overview", "概要")),
        (
            Tab::Genres,
            "/annict/genres",
            copy(lang, "Genres", "ジャンル"),
        ),
        (
            Tab::Statistics,
            "/annict/stats",
            copy(lang, "Watch statistics", "視聴統計"),
        ),
    ];
    html! {
        div class="annict-summary" {
            (service::profile(link, lang))
            div class="annict-calendar-slot" { (calendar) }
            nav class="annict-tabs" aria-label=(copy(lang, "Annict sections", "Annictのタブ")) {
                @for (tab, path, label) in tabs {
                    a   href=(path)
                        data-replace-navigation
                        aria-current=[(tab == active).then_some("page")]
                    { (label) }
                }
            }
        }
        @if let Some(heading) = heading {
            section
                class=({
                    if active == Tab::Statistics {
                        "detail genre-page stats-page"
                    } else {
                        "detail genre-page"
                    }
                })
                aria-labelledby="annict-panel-title"
            {
                h2 class="annict-panel-title" id="annict-panel-title" { (heading) }
                (content)
            }
        } @else { (content) }
    }
}
