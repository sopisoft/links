use std::{
    sync::OnceLock,
    time::{Duration, Instant},
};

use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use tokio::sync::Mutex;

struct Cached {
    at: Instant,
    timestamp: u64,
    data: Value,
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
static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

pub async fn api() -> Response {
    match load().await {
        Some(result) => Json(result).into_response(),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            [(header::RETRY_AFTER, "30")],
        )
            .into_response(),
    }
}

pub async fn load() -> Option<Value> {
    let mut slot = CACHE.lock().await;
    if let Some(entry) = &slot.content
        && entry.at.elapsed() < Duration::from_secs(600)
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
                data,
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

fn cached_result(entry: &Cached, stale: bool) -> Value {
    json!({ "data": entry.data, "fetchedAt": entry.timestamp, "stale": stale })
}

async fn fetch_repositories() -> Option<Value> {
    let client = CLIENT.get_or_init(reqwest::Client::new);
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
            let batch: Vec<Value> = request.send().await.ok()?.error_for_status().ok()?.json().await.ok()?;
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
    repos.sort_by_key(|repo| {
        std::cmp::Reverse(repo["stargazers_count"].as_u64().unwrap_or_default())
    });
    Some(Value::Array(repos.into_iter().take(20).map(|repo| json!({
        "id": repo["id"], "name": repo["name"], "description": repo["description"],
        "language": repo["language"], "url": repo["html_url"], "stars": repo["stargazers_count"]
    })).collect()))
}
