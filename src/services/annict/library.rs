use std::{collections::BTreeMap, sync::Arc, time::Duration};

use crate::services::cache::Cache;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Deserialize, Serialize)]
pub struct Work {
    pub id: u64,
    pub title: String,
    pub mal_id: Option<u64>,
    pub status: String,
    pub year: Option<u16>,
}

pub(in crate::services) static CACHE: Cache<Arc<[Work]>> =
    Cache::new("annict-library", Duration::from_secs(7200));

pub(crate) fn cached() -> Option<Arc<[Work]>> {
    CACHE.cached().map(|(data, _, _)| data)
}

pub async fn load() -> Option<Arc<[Work]>> {
    CACHE.load(fetch_snapshot()).await.map(|(data, _, _)| data)
}

pub(in crate::services) async fn fetch_snapshot() -> Option<Arc<[Work]>> {
    let data = tokio::time::timeout(Duration::from_secs(20), fetch(crate::services::http()))
        .await
        .ok()??;
    Some(data.into())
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
