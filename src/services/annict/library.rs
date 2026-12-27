use std::{
    collections::BTreeMap,
    sync::Arc,
    time::{Duration, Instant},
};

use serde_json::Value;
use tokio::sync::Mutex;

pub struct Work {
    pub id: u64,
    pub title: String,
    pub mal_id: Option<u64>,
    pub status: String,
    pub year: Option<u16>,
}

#[derive(Default)]
struct Cache {
    entry: Option<(Instant, Arc<[Work]>)>,
    retry_after: Option<Instant>,
}

static CACHE: Mutex<Cache> = Mutex::const_new(Cache {
    entry: None,
    retry_after: None,
});

const FRESH_FOR: Duration = Duration::from_secs(3600);

pub(crate) fn cached() -> Option<Arc<[Work]>> {
    let cache = CACHE.try_lock().ok()?;
    let (time, data) = cache.entry.as_ref()?;
    (time.elapsed() < FRESH_FOR).then(|| Arc::clone(data))
}

pub async fn load() -> Option<Arc<[Work]>> {
    let mut cache = CACHE.lock().await;
    let fresh = cache
        .entry
        .as_ref()
        .is_some_and(|(time, _)| time.elapsed() < FRESH_FOR);
    if !fresh && cache.retry_after.is_none_or(|time| time <= Instant::now()) {
        let client = crate::services::http();
        if let Ok(Some(works)) = tokio::time::timeout(Duration::from_secs(20), fetch(client)).await
        {
            cache.entry = Some((Instant::now(), works.into()));
            cache.retry_after = None;
        } else {
            cache.retry_after = Some(Instant::now() + Duration::from_secs(300));
        }
    }
    let (time, works) = cache.entry.as_ref()?;
    (time.elapsed() < Duration::from_secs(86_400)).then(|| Arc::clone(works))
}

async fn fetch(client: &reqwest::Client) -> Option<Vec<Work>> {
    let token = std::env::var("ANNICT_TOKEN").ok()?;
    let me = get(
        client,
        "https://api.annict.com/v1/me?fields=username",
        &token,
    )
    .await?;
    if me["username"] != "sopi" {
        return None;
    }
    let mut page = 1;
    let mut works = BTreeMap::new();
    loop {
        let url = format!(
            "https://api.annict.com/v1/me/works?fields=id,title,mal_anime_id,status.kind,released_on,season_name&sort_id=asc&per_page=50&page={page}"
        );
        let batch = get(client, &url, &token).await?;
        for work in batch["works"].as_array()? {
            let id = work["id"].as_u64()?;
            let mal_id = work["mal_anime_id"]
                .as_u64()
                .or_else(|| work["mal_anime_id"].as_str()?.parse().ok())
                .filter(|id| *id > 0 && *id <= i32::MAX as u64);
            let year = [&work["released_on"], &work["season_name"]]
                .into_iter()
                .filter_map(Value::as_str)
                .find_map(|date| date.split_once('-')?.0.parse::<u16>().ok())
                .filter(|year| *year > 1900);
            works.insert(
                id,
                Work {
                    id,
                    mal_id,
                    year,
                    title: work["title"].as_str().unwrap_or("—").to_owned(),
                    status: work["status"]["kind"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned(),
                },
            );
        }
        if batch["next_page"].is_null() {
            return Some(works.into_values().collect());
        }
        let next = batch["next_page"].as_u64()?;
        if next <= page {
            return None;
        }
        page = next;
    }
}

async fn get(client: &reqwest::Client, url: &str, token: &str) -> Option<Value> {
    client
        .get(url)
        .bearer_auth(token)
        .header("User-Agent", "sopi.dev")
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()
}
