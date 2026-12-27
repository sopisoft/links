use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use chrono::{DateTime, Days as CalendarDays, Utc};
use scraper::{Html, Selector};

use crate::services::{
    heatmap::{Day, Days},
    http,
};

pub(in crate::services) async fn activity() -> Option<Days> {
    let client = http();
    if let Ok(Some(days)) = tokio::time::timeout(Duration::from_secs(25), fetch_year(client)).await
    {
        return Some(days);
    }

    let markup = client
        .get("https://annict.com/fragment/@sopi/tracking_heatmap")
        .header("User-Agent", "sopi.dev")
        .header("Turbo-Frame", "tracking-heatmap")
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()?;
    let cells = Selector::parse(".c-tracking-heatmap__day[title]").ok()?;
    let days: Days = Html::parse_fragment(&markup)
        .select(&cells)
        .filter_map(|cell| {
            let (date, count) = cell.attr("title")?.split_once(": ")?;
            chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
            let level = cell
                .value()
                .classes()
                .find_map(|class| class.strip_prefix("c-tracking-heatmap__density-"))?
                .parse()
                .ok()?;
            (level <= 4).then(|| {
                (
                    date.to_owned(),
                    Day {
                        level,
                        records: count.parse().ok(),
                    },
                )
            })
        })
        .collect();
    (!days.is_empty()).then_some(days)
}

async fn fetch_year(client: &reqwest::Client) -> Option<Days> {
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
