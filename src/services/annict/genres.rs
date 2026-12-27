use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use tokio::sync::Mutex;

use super::library;

#[derive(Clone)]
pub struct Genre {
    pub name: String,
    pub count: usize,
    pub works: Vec<Preview>,
}

#[derive(Clone)]
pub struct Preview {
    pub id: u64,
    pub title: String,
    pub cover: Option<String>,
    pub cover_2x: Option<String>,
}

#[derive(Default)]
struct Cache {
    entry: Option<(Instant, Arc<[Genre]>)>,
    retry_after: Option<Instant>,
}

static CACHE: Mutex<Cache> = Mutex::const_new(Cache {
    entry: None,
    retry_after: None,
});

const FRESH_FOR: Duration = Duration::from_secs(3600);

pub(crate) fn cached() -> Option<Arc<[Genre]>> {
    let cache = CACHE.try_lock().ok()?;
    let (time, data) = cache.entry.as_ref()?;
    (time.elapsed() < FRESH_FOR).then(|| Arc::clone(data))
}

pub async fn load() -> Option<Arc<[Genre]>> {
    let mut cache = CACHE.lock().await;
    let now = Instant::now();
    let fresh = cache
        .entry
        .as_ref()
        .is_some_and(|(time, _)| time.elapsed() < FRESH_FOR);
    if !fresh && cache.retry_after.is_none_or(|deadline| deadline <= now) {
        let client = crate::services::http();
        if let Ok(Some(data)) = tokio::time::timeout(Duration::from_secs(35), fetch(client)).await {
            cache.entry = Some((Instant::now(), data.into()));
            cache.retry_after = None;
        } else {
            cache.retry_after = Some(Instant::now() + Duration::from_secs(300));
        }
    }
    let (time, data) = cache.entry.as_ref()?;
    if time.elapsed() >= Duration::from_secs(86_400) {
        return None;
    }
    Some(Arc::clone(data))
}

async fn fetch(client: &reqwest::Client) -> Option<Vec<Genre>> {
    let library = library::load().await?;
    let works: Vec<_> = library
        .iter()
        .filter(|work| work.status == "watched")
        .collect();
    let ids: Vec<_> = works
        .iter()
        .filter_map(|work| work.mal_id)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut genres_by_id = BTreeMap::new();
    for batch in ids.chunks(50) {
        let response: Value = client.post("https://graphql.anilist.co")
            .header("User-Agent", "sopi.dev")
            .timeout(Duration::from_secs(5))
            .json(&json!({
                "query": "query ($ids: [Int]) { Page(perPage: 50) { media(type: ANIME, idMal_in: $ids) { idMal genres coverImage { medium large extraLarge } } } }",
                "variables": { "ids": batch },
            }))
            .send().await.ok()?.error_for_status().ok()?.json().await.ok()?;
        if response.get("errors").is_some() {
            return None;
        }
        for media in response["data"]["Page"]["media"].as_array()? {
            let (Some(id), Some(genres)) = (media["idMal"].as_u64(), media["genres"].as_array())
            else {
                continue;
            };
            let genres: BTreeSet<_> = genres
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect();
            if !genres.is_empty() {
                let covers = &media["coverImage"];
                let cover = ["large", "extraLarge", "medium"]
                    .into_iter()
                    .find_map(|size| covers[size].as_str().and_then(cover_url));
                let cover_2x = covers["extraLarge"]
                    .as_str()
                    .and_then(cover_url)
                    .filter(|url| Some(url) != cover.as_ref());
                genres_by_id.insert(id, (genres, cover, cover_2x));
            }
        }
    }

    let mut grouped = BTreeMap::new();
    for work in works.iter().rev() {
        let Some((genres, cover, cover_2x)) = work.mal_id.and_then(|id| genres_by_id.get(&id))
        else {
            continue;
        };
        for name in genres {
            let genre = grouped.entry(name.clone()).or_insert_with(|| Genre {
                name: name.clone(),
                count: 0,
                works: Vec::new(),
            });
            genre.count += 1;
            genre.works.push(Preview {
                id: work.id,
                title: work.title.clone(),
                cover: cover.clone(),
                cover_2x: cover_2x.clone(),
            });
        }
    }
    let mut genres: Vec<_> = grouped.into_values().collect();
    genres.sort_by_key(|genre| std::cmp::Reverse(genre.count));
    Some(genres)
}

fn cover_url(raw: &str) -> Option<String> {
    let url = reqwest::Url::parse(raw).ok()?;
    (url.scheme() == "https" && url.host_str() == Some("s4.anilist.co")).then(|| url.into())
}

impl Genre {
    pub fn slug(&self) -> String {
        self.name.to_ascii_lowercase().replace(' ', "-")
    }
}
