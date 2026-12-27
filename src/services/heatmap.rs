use std::{
    collections::BTreeMap,
    sync::OnceLock,
    time::{Duration, Instant, SystemTime},
};

use chrono::{DateTime, Days as CalendarDays, Utc};
use maud::{Html, html};
use scraper::{Html as Document, Selector};
use tokio::sync::Mutex;

use super::misskey;
use crate::pages::{copy, i18n::Lang};

type Days = BTreeMap<String, Day>;

#[derive(Clone, Copy)]
struct Day {
    level: u8,
    records: Option<u64>,
}

#[derive(Clone, Copy)]
pub enum Source {
    Github,
    Annict,
    Misskey,
}

#[derive(Default)]
struct Cache {
    days: Days,
    updated: Option<Instant>,
    retry_after: Option<Instant>,
}

static GITHUB: Mutex<Cache> = Mutex::const_new(Cache {
    days: BTreeMap::new(),
    updated: None,
    retry_after: None,
});
static ANNICT: Mutex<Cache> = Mutex::const_new(Cache {
    days: BTreeMap::new(),
    updated: None,
    retry_after: None,
});
static MISSKEY: Mutex<Cache> = Mutex::const_new(Cache {
    days: BTreeMap::new(),
    updated: None,
    retry_after: None,
});
static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

async fn load(source: Source) -> Days {
    let cache = match source {
        Source::Github => &GITHUB,
        Source::Annict => &ANNICT,
        Source::Misskey => &MISSKEY,
    };
    let mut cache = cache.lock().await;
    let now = Instant::now();
    let fresh = cache
        .updated
        .is_some_and(|last| last.elapsed() < Duration::from_secs(1800));
    if !fresh && cache.retry_after.is_none_or(|retry| retry <= now) {
        if let Some(days) = fetch(source).await {
            cache.days = days;
            cache.updated = Some(Instant::now());
            cache.retry_after = None;
        } else {
            cache.retry_after = Some(Instant::now() + Duration::from_secs(60));
        }
    }
    if cache
        .updated
        .is_some_and(|last| last.elapsed() < Duration::from_secs(86_400))
    {
        cache.days.clone()
    } else {
        Days::new()
    }
}

pub async fn annict_monthly() -> Vec<(String, u64)> {
    let mut totals = BTreeMap::new();
    for (date, day) in load(Source::Annict).await {
        if let (Some(month), Some(count)) = (date.get(..7), day.records) {
            *totals.entry(month.to_owned()).or_insert(0) += count;
        }
    }
    totals.into_iter().collect()
}

pub async fn render(source: Source, lang: Lang) -> Html {
    let days = load(source).await;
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
            @if let (Some((first, _)), Some((last, _))) = (days.first_key_value(), days.last_key_value())
            {
                div class="heatmap-scroll" tabindex="0" role="region" aria-label=(heading) {
                    ul class="heatmap" data-service=(palette) role="list" {
                        @for (date, day) in &days {
                            @let level = day.level;
                            @let label = format!("{date} · {} {level}/4", copy(lang, "Activity level", "活動レベル"));
                            li data-level=(level) title=(&label) { span class="visually-hidden" { (label) } }
                        }
                    }
                }
                p class="heatmap-range" {
                    time datetime=(first) { (first) } " — " time datetime=(last) { (last) }
                }
            } @else {
                p class="notice" { (copy(lang, "Activity data is temporarily unavailable.", "活動データを一時的に取得できません。")) }
            }
        }
    }
}

async fn fetch(source: Source) -> Option<Days> {
    let client = CLIENT.get_or_init(reqwest::Client::new);
    if matches!(source, Source::Annict)
        && let Ok(Some(days)) =
            tokio::time::timeout(Duration::from_secs(25), fetch_annict_year(client)).await
    {
        return Some(days);
    }
    let url = match source {
        Source::Github => "https://github.com/users/sopisoft/contributions",
        Source::Annict => "https://annict.com/fragment/@sopi/tracking_heatmap",
        Source::Misskey => return fetch_misskey().await,
    };
    let mut request = client
        .get(url)
        .header("User-Agent", "sopi.dev")
        .timeout(Duration::from_secs(5));
    if matches!(source, Source::Annict) {
        request = request.header("Turbo-Frame", "tracking-heatmap");
    }
    let markup = request
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()?;
    parse(source, &markup)
}

fn parse(source: Source, markup: &str) -> Option<Days> {
    let selector = Selector::parse(match source {
        Source::Github => "td.ContributionCalendar-day[data-date][data-level]",
        Source::Annict => ".c-tracking-heatmap__day[title]",
        Source::Misskey => return None,
    })
    .ok()?;
    let days: Days = Document::parse_fragment(markup)
        .select(&selector)
        .filter_map(|cell| {
            let (date, level) = match source {
                Source::Github => (cell.attr("data-date")?, cell.attr("data-level")?),
                Source::Annict => (
                    cell.attr("title")?.split_once(": ")?.0,
                    cell.value()
                        .classes()
                        .find_map(|class| class.strip_prefix("c-tracking-heatmap__density-"))?,
                ),
                Source::Misskey => return None,
            };
            let level: u8 = level.parse().ok()?;
            let valid_date = date.len() == 10
                && date.bytes().enumerate().all(|(index, byte)| {
                    if matches!(index, 4 | 7) {
                        byte == b'-'
                    } else {
                        byte.is_ascii_digit()
                    }
                });
            let records = if matches!(source, Source::Annict) {
                cell.attr("title")
                    .and_then(|title| title.split_once(": "))
                    .and_then(|(_, count)| count.parse().ok())
            } else {
                None
            };
            (level <= 4 && valid_date).then(|| (date.to_owned(), Day { level, records }))
        })
        .collect();
    (!days.is_empty()).then_some(days)
}

async fn fetch_misskey() -> Option<Days> {
    let profile = misskey::load().await?;
    let client = CLIENT.get_or_init(reqwest::Client::new);
    let now = DateTime::<Utc>::from(SystemTime::now());
    let payload = misskey::post(
        client, "https://misskey.io/api/charts/user/notes",
        serde_json::json!({ "userId": profile.id, "span": "day", "limit": 365, "offset": now.timestamp_millis() }),
    ).await?;
    let counts = payload["inc"].as_array()?;
    let mut days = Days::new();
    for (offset, count) in counts.iter().take(365).enumerate() {
        let date = now
            .date_naive()
            .checked_sub_days(CalendarDays::new(offset as u64))?;
        let level = match count.as_u64()? {
            0 => 0,
            1 => 1,
            2..=3 => 2,
            4..=7 => 3,
            _ => 4,
        };
        days.insert(
            date.to_string(),
            Day {
                level,
                records: None,
            },
        );
    }
    (!days.is_empty()).then_some(days)
}

async fn fetch_annict_year(client: &reqwest::Client) -> Option<Days> {
    const QUERY: &str = "query ($after: String) {
        viewer {
            username
            records(first: 100, after: $after, orderBy: {field: CREATED_AT, direction: DESC}) {
                nodes { createdAt }
                pageInfo { hasNextPage endCursor }
            }
        }
    }";
    let token = std::env::var("ANNICT_TOKEN").ok()?;
    let jst = chrono::FixedOffset::east_opt(9 * 3600)?;
    let today = DateTime::<Utc>::from(SystemTime::now())
        .with_timezone(&jst)
        .date_naive();
    let first = today.checked_sub_days(CalendarDays::new(364))?;
    let mut daily = BTreeMap::new();
    let mut cursor: Option<String> = None;
    loop {
        let data: serde_json::Value = client
            .post("https://api.annict.com/graphql")
            .bearer_auth(&token)
            .header("User-Agent", "sopi.dev")
            .timeout(Duration::from_secs(5))
            .json(&serde_json::json!({ "query": QUERY, "variables": { "after": cursor } }))
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?
            .json()
            .await
            .ok()?;
        let viewer = &data["data"]["viewer"];
        if data.get("errors").is_some() || viewer["username"] != "sopi" {
            return None;
        }
        let records = &viewer["records"];
        let mut reached_start = false;
        for record in records["nodes"].as_array()? {
            let date = DateTime::parse_from_rfc3339(record["createdAt"].as_str()?)
                .ok()?
                .with_timezone(&jst)
                .date_naive();
            if date < first {
                reached_start = true;
            } else if date <= today {
                *daily.entry(date).or_insert(0u64) += 1;
            }
        }
        if reached_start || !records["pageInfo"]["hasNextPage"].as_bool()? {
            break;
        }
        let next = records["pageInfo"]["endCursor"].as_str()?;
        if cursor.as_deref() == Some(next) {
            return None;
        }
        cursor = Some(next.to_owned());
    }

    let mut days = Days::new();
    for offset in 0..365 {
        let date = first.checked_add_days(CalendarDays::new(offset))?;
        let count = daily.get(&date).copied().unwrap_or_default();
        let level = match count {
            0 => 0,
            1..=3 => 1,
            4..=6 => 2,
            7..=9 => 3,
            _ => 4,
        };
        days.insert(
            date.to_string(),
            Day {
                level,
                records: Some(count),
            },
        );
    }
    Some(days)
}
