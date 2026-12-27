use maud::{Html, html};

use crate::{
    pages::{copy, i18n::Lang},
    services::annict::counts::Counts,
};

pub(super) fn render(counts: Counts, lang: Lang) -> Html {
    html! {
        dl class="service-stats" {
            @for (title, count) in {
                [
                    (
                        copy(lang, "Currently watching", "視聴中のアニメ"),
                        counts.watching,
                    ),
                    (
                        copy(lang, "Watched anime", "視聴済みのアニメ"),
                        counts.watched,
                    ),
                    (
                        copy(lang, "Logged episodes", "記録したエピソード"),
                        counts.records,
                    ),
                ]
            } {
                div {
                    dt { (title) }
                    dd {
                        @if let Some(count) = count { (count) } @else { "—" }
                    }
                }
            }
        }
    }
}
