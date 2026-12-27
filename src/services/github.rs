use std::time::{Duration, Instant};

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

#[derive(Deserialize, Serialize)]
pub struct Repository {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub language: Option<String>,
    #[serde(rename(deserialize = "html_url", serialize = "url"))]
    pub url: String,
    #[serde(rename(deserialize = "stargazers_count", serialize = "stars"))]
    pub stars: u64,
}

pub struct Repositories {
    pub entries: Arc<[Repository]>,
    pub fetched_at: u64,
    pub stale: bool,
}

struct Cached {
    at: Instant,
    timestamp: u64,
    data: Arc<[Repository]>,
}

#[derive(Default)]
struct CacheSlot {
    content: Option<Cached>,
    retry_after: Option<Instant>,
}

static CACHE: Mutex<CacheSlot> = Mutex::const_new(CacheSlot {
    content: None,
    retry_after: None,
});

const FRESH_FOR: Duration = Duration::from_secs(600);

pub(crate) fn cached() -> Option<Repositories> {
    let cache = CACHE.try_lock().ok()?;
    let entry = cache.content.as_ref()?;
    (entry.at.elapsed() < FRESH_FOR).then(|| cached_result(entry, false))
}

pub async fn load() -> Option<Repositories> {
    let mut slot = CACHE.lock().await;
    if let Some(entry) = &slot.content
        && entry.at.elapsed() < FRESH_FOR
    {
        return Some(cached_result(entry, false));
    }
    if slot
        .retry_after
        .is_none_or(|deadline| deadline <= Instant::now())
    {
        if let Some(data) = fetch_repositories().await {
            let entry = Cached {
                at: Instant::now(),
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
                data: data.into(),
            };
            let result = cached_result(&entry, false);
            slot.content = Some(entry);
            slot.retry_after = None;
            return Some(result);
        }
        slot.retry_after = Some(Instant::now() + Duration::from_secs(30));
    }
    if let Some(entry) = &slot.content
        && entry.at.elapsed() < Duration::from_secs(86_400)
    {
        return Some(cached_result(entry, true));
    }
    None
}

fn cached_result(entry: &Cached, stale: bool) -> Repositories {
    Repositories {
        entries: Arc::clone(&entry.data),
        fetched_at: entry.timestamp,
        stale,
    }
}

async fn fetch_repositories() -> Option<Vec<Repository>> {
    let client = crate::services::http();
    let token = std::env::var("GITHUB_TOKEN").ok();
    let repos = tokio::time::timeout(Duration::from_secs(8), async {
        let mut repos = Vec::new();
        for page in 1.. {
            let mut request = client
                .get(format!("https://api.github.com/users/sopisoft/repos?sort=full_name&per_page=100&page={page}"))
                .header("User-Agent", "sopi.dev")
                .header("Accept", "application/vnd.github+json");
            if let Some(token) = &token {
                request = request.bearer_auth(token);
            }
            let batch: Vec<Repository> = request.send().await.ok()?.error_for_status().ok()?.json().await.ok()?;
            let last = batch.len() < 100;
            repos.extend(batch);
            if last {
                return Some(repos);
            }
        }
        None
    })
    .await
    .ok()??;
    let mut repos = repos;
    repos.sort_by_key(|repo| std::cmp::Reverse(repo.stars));
    repos.truncate(20);
    Some(repos)
}

pub(super) async fn activity() -> Option<super::heatmap::Days> {
    use super::heatmap::{Day, Days};
    use scraper::{Html, Selector};

    let markup = super::http()
        .get("https://github.com/users/sopisoft/contributions")
        .header("User-Agent", "sopi.dev")
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()?;
    let cells = Selector::parse("td.ContributionCalendar-day[data-date][data-level]").ok()?;
    let days: Days = Html::parse_fragment(&markup)
        .select(&cells)
        .filter_map(|cell| {
            let date = cell.attr("data-date")?;
            chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
            let level = cell.attr("data-level")?.parse().ok()?;
            (level <= 4).then(|| {
                (
                    date.to_owned(),
                    Day {
                        level,
                        records: None,
                    },
                )
            })
        })
        .collect();
    (!days.is_empty()).then_some(days)
}
