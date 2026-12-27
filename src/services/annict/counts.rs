use std::time::{Duration, Instant};

use scraper::{Html, Selector};
use serde_json::Value;
use tokio::sync::Mutex;

#[derive(Clone, Copy, Default)]
pub struct Counts {
    pub watching: Option<u64>,
    pub watched: Option<u64>,
    pub records: Option<u64>,
}

static CACHE: Mutex<Option<(Instant, Counts)>> = Mutex::const_new(None);

const FRESH_FOR: Duration = Duration::from_secs(600);

pub(crate) fn cached() -> Option<Counts> {
    let (time, counts) = (*CACHE.try_lock().ok()?)?;
    (time.elapsed() < FRESH_FOR).then_some(counts)
}

pub async fn counts() -> Counts {
    let mut cache = CACHE.lock().await;
    if let Some((time, counts)) = *cache
        && time.elapsed() < FRESH_FOR
    {
        return counts;
    }
    let client = crate::services::http();
    let counts = if let Some(counts) = from_api(client).await {
        counts
    } else {
        from_public_pages(client).await
    };
    if counts.watching.is_none() && counts.watched.is_none() && counts.records.is_none() {
        return cache
            .filter(|(time, _)| time.elapsed() < Duration::from_secs(86_400))
            .map_or(counts, |(_, counts)| counts);
    }
    *cache = Some((Instant::now(), counts));
    counts
}

async fn from_api(client: &reqwest::Client) -> Option<Counts> {
    let token = std::env::var("ANNICT_TOKEN")
        .ok()
        .filter(|token| !token.is_empty())?;
    let body: Value = client
        .get("https://api.annict.com/v1/users?filter_usernames=sopi&fields=username,watching_count,watched_count,records_count")
        .bearer_auth(token)
        .header("User-Agent", "sopi.dev")
        .timeout(Duration::from_secs(4))
        .send().await.ok()?.error_for_status().ok()?.json().await.ok()?;
    let user = body["users"]
        .as_array()?
        .iter()
        .find(|user| user["username"] == "sopi")?;
    Some(Counts {
        watching: Some(user["watching_count"].as_u64()?),
        watched: Some(user["watched_count"].as_u64()?),
        records: Some(user["records_count"].as_u64()?),
    })
}

async fn from_public_pages(client: &reqwest::Client) -> Counts {
    let (profile, library) = tokio::join!(
        public_page(client, "https://annict.com/@sopi"),
        public_page(client, "https://annict.com/@sopi/watching"),
    );
    Counts {
        watching: count_on_page(profile.as_deref(), r#"a[href="/@sopi/watching"] .h3"#)
            .or_else(|| count_on_page(library.as_deref(), r#"a[href="/@sopi/watching"] .badge"#)),
        watched: count_on_page(library.as_deref(), r#"a[href="/@sopi/watched"] .badge"#),
        records: count_on_page(profile.as_deref(), r#"a[href="/@sopi/records"] .h3"#),
    }
}

async fn public_page(client: &reqwest::Client, url: &str) -> Option<String> {
    client
        .get(url)
        .header("User-Agent", "sopi.dev")
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .await
        .ok()
}

fn count_on_page(page: Option<&str>, selector: &str) -> Option<u64> {
    let selector = Selector::parse(selector).ok()?;
    let document = Html::parse_document(page?);
    let node = document.select(&selector).next()?;
    node.text()
        .collect::<String>()
        .trim()
        .replace(',', "")
        .parse()
        .ok()
}
