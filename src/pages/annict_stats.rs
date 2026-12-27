use std::collections::BTreeMap;

use maud::{Html, html};

use crate::{
    pages::{charts, copy, genres::genre_label, i18n::Lang},
    services::{
        annict::{genres, library},
        heatmap,
    },
};

pub async fn render(lang: Lang) -> Html {
    let (works, genres, monthly) =
        tokio::join!(library::load(), genres::load(), heatmap::annict_monthly());
    render_with(lang, works.as_deref(), genres.as_deref(), monthly)
}

pub fn cached(lang: Lang) -> Option<Html> {
    let works = library::cached()?;
    let genres = genres::cached()?;
    let days = heatmap::cached(heatmap::Source::Annict)?;
    Some(render_with(
        lang,
        Some(&works),
        Some(&genres),
        heatmap::monthly(&days),
    ))
}

fn render_with(
    lang: Lang,
    works: Option<&[library::Work]>,
    genres: Option<&[genres::Genre]>,
    monthly: Vec<(String, u64)>,
) -> Html {
    let empty = copy(lang, "No data", "データなし");
    let monthly = monthly
        .into_iter()
        .map(|(month, count)| (month, count as usize))
        .collect();

    html! {
        div class="stats-layout" {
            @if let Some(works) = works {
                @let (statuses, years) = distributions(works, lang);
                ({
                    charts::chart(
                        copy(lang, "Watch status", "ステータス分布"),
                        &statuses,
                        charts::Kind::Doughnut,
                        empty,
                    )
                })
                ({
                    charts::chart(
                        copy(
                            lang,
                            "Logged episodes by month",
                            "月別に記録したエピソード",
                        ),
                        &monthly,
                        charts::Kind::Trend,
                        empty,
                    )
                })
                ({
                    charts::chart(
                        copy(
                            lang,
                            "Release year of watched anime",
                            "放送年別の視聴済みアニメ",
                        ),
                        &histogram(&years),
                        charts::Kind::Histogram,
                        empty,
                    )
                })
            } @else {
                ({
                    charts::chart(
                        copy(
                            lang,
                            "Logged episodes by month",
                            "月別に記録したエピソード",
                        ),
                        &monthly,
                        charts::Kind::Trend,
                        empty,
                    )
                })
            }
            @if let Some(genres) = genres.filter(|genres| !genres.is_empty()) {
                @let series = genres
                    .iter()
                    .map(|genre| (genre_label(&genre.name, lang).to_owned(), genre.count))
                    .collect();
                ({
                    charts::chart(
                        copy(lang, "Genre distribution", "ジャンル分布"),
                        &series,
                        charts::Kind::Ranking,
                        empty,
                    )
                })
            }
        }
    }
}

fn distributions(works: &[library::Work], lang: Lang) -> (charts::Series, BTreeMap<u16, usize>) {
    let mut statuses = BTreeMap::new();
    let mut years = BTreeMap::new();
    for work in works {
        *statuses.entry(work.status.as_str()).or_insert(0) += 1;
        if work.status == "watched"
            && let Some(year) = work.year
        {
            *years.entry(year).or_insert(0) += 1;
        }
    }
    let series = [
        ("watching", "Watching", "見てる"),
        ("wanna_watch", "Plan to watch", "見たい"),
        ("watched", "Watched", "見た"),
        ("on_hold", "On hold", "一時中断"),
        ("stop_watching", "Dropped", "視聴中止"),
    ]
    .into_iter()
    .map(|(key, en, ja)| {
        (
            copy(lang, en, ja).to_owned(),
            statuses.get(key).copied().unwrap_or_default(),
        )
    })
    .collect();
    (series, years)
}

fn histogram(years: &BTreeMap<u16, usize>) -> charts::Series {
    let (Some((&first, _)), Some((&last, _))) = (years.first_key_value(), years.last_key_value())
    else {
        return Vec::new();
    };
    (first..=last)
        .map(|year| {
            (
                year.to_string(),
                years.get(&year).copied().unwrap_or_default(),
            )
        })
        .collect()
}
