use maud::{Html, html};

use crate::{
    pages::{copy, i18n::Lang},
    services::heatmap::{Days, Source},
};

pub fn render(source: Source, days: Days, lang: Lang) -> Html {
    let palette = match source {
        Source::Github => "github",
        Source::Annict => "annict",
        Source::Misskey => "misskey",
    };
    let heading = match source {
        Source::Github => copy(lang, "Contributions", "コントリビューション"),
        Source::Annict => copy(lang, "Watch history", "視聴記録"),
        Source::Misskey => copy(lang, "Posting history", "投稿カレンダー"),
    };
    html! {
        section class="activity" {
            h2 { (heading) }
            @if let (Some((first, _)), Some((last, _))) = (days.first_key_value(), days.last_key_value()) {
                div class="heatmap-scroll" tabindex="0" role="region" aria-label=(heading) {
                    ul class="heatmap" data-service=(palette) role="list" {
                        @for (date, day) in &days {
                            @let level = day.level;
                            @let label = format!(
                                "{date} · {} {level}/4",
                                copy(lang, "Activity level", "活動レベル"),
                            );
                            li data-level=(level) title=(&label) {
                                span class="visually-hidden" { (label) }
                            }
                        }
                    }
                }
                p class="heatmap-range" {
                    time datetime=(first) { (first) }
                    " — "
                    time datetime=(last) { (last) }
                }
            } @else {
                p class="notice" {
                    ({
                        copy(
                            lang,
                            "Activity data is temporarily unavailable.",
                            "活動データを一時的に取得できません。",
                        )
                    })
                }
            }
        }
    }
}
