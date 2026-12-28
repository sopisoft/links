use std::time::Duration;

use std::sync::Arc;

use super::cache::Cache;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(try_from = "RepositoryData")]
pub struct Repository {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub language: Option<String>,
    pub url: String,
    pub stars: u64,
}

#[derive(Deserialize)]
struct RepositoryData {
    id: u64,
    name: String,
    description: Option<String>,
    language: Option<String>,
    url: Option<String>,
    html_url: Option<String>,
    #[serde(alias = "stargazers_count")]
    stars: u64,
}

impl TryFrom<RepositoryData> for Repository {
    type Error = &'static str;

    fn try_from(data: RepositoryData) -> Result<Self, Self::Error> {
        Ok(Self {
            id: data.id,
            name: data.name,
            description: data.description,
            language: data.language,
            url: data.html_url.or(data.url).ok_or("missing repository URL")?,
            stars: data.stars,
        })
    }
}

pub struct Repositories {
    pub entries: Arc<[Repository]>,
    pub fetched_at: u64,
    pub stale: bool,
}

pub(super) static CACHE: Cache<Arc<[Repository]>> =
    Cache::new("github-repositories", Duration::from_secs(3600));

pub(crate) fn cached() -> Option<Repositories> {
    CACHE.cached().map(repositories)
}

pub async fn load() -> Option<Repositories> {
    CACHE.load(fetch()).await.map(repositories)
}

pub(super) async fn fetch() -> Option<Arc<[Repository]>> {
    fetch_repositories().await.map(Into::into)
}

fn repositories((entries, fetched_at, stale): (Arc<[Repository]>, u64, bool)) -> Repositories {
    Repositories {
        entries,
        fetched_at,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_response_can_be_restored_from_cached_json() {
        let response = serde_json::json!({
            "id": 1, "name": "test", "html_url": "https://github.com/sopisoft/test",
            "url": "https://api.github.com/repos/sopisoft/test", "stargazers_count": 3
        });
        let repository: Repository = serde_json::from_value(response).unwrap();
        let saved = serde_json::to_value(repository).unwrap();
        assert_eq!(saved["stars"], 3);
        let restored: Repository = serde_json::from_value(saved).unwrap();
        assert_eq!(restored.url, "https://github.com/sopisoft/test");
        assert_eq!(restored.stars, 3);
    }
}
