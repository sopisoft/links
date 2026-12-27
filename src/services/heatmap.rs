use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use tokio::sync::Mutex;

use super::{annict, github, misskey};

pub(crate) type Days = BTreeMap<String, Day>;

#[derive(Clone, Copy)]
pub(crate) struct Day {
    pub level: u8,
    pub records: Option<u64>,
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

fn cache_for(source: Source) -> &'static Mutex<Cache> {
    match source {
        Source::Github => &GITHUB,
        Source::Annict => &ANNICT,
        Source::Misskey => &MISSKEY,
    }
}

const FRESH_FOR: Duration = Duration::from_secs(1800);

pub(crate) fn cached(source: Source) -> Option<Days> {
    let cache = cache_for(source).try_lock().ok()?;
    (cache.updated?.elapsed() < FRESH_FOR).then(|| cache.days.clone())
}

pub(crate) async fn load(source: Source) -> Days {
    let mut cache = cache_for(source).lock().await;
    let now = Instant::now();
    let fresh = cache.updated.is_some_and(|last| last.elapsed() < FRESH_FOR);
    if !fresh && cache.retry_after.is_none_or(|retry| retry <= now) {
        let fetched = match source {
            Source::Github => github::activity().await,
            Source::Annict => annict::records::activity().await,
            Source::Misskey => misskey::activity().await,
        };
        if let Some(days) = fetched {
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
    monthly(&load(Source::Annict).await)
}

pub(crate) fn monthly(days: &Days) -> Vec<(String, u64)> {
    let mut totals = BTreeMap::new();
    for (date, day) in days {
        if let (Some(month), Some(count)) = (date.get(..7), day.records) {
            *totals.entry(month.to_owned()).or_insert(0) += count;
        }
    }
    totals.into_iter().collect()
}
