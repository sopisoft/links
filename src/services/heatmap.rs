use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, time::Duration};

use super::{annict, cache::Cache, github, misskey};

pub(crate) type Days = BTreeMap<String, Day>;

#[derive(Clone, Copy, Deserialize, Serialize)]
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

pub(super) static GITHUB: Cache<Days> = Cache::new("github-activity", Duration::from_secs(7200));
pub(super) static ANNICT: Cache<Days> = Cache::new("annict-activity", Duration::from_secs(7200));
pub(super) static MISSKEY: Cache<Days> = Cache::new("misskey-activity", Duration::from_secs(7200));

fn cache_for(source: Source) -> &'static Cache<Days> {
    match source {
        Source::Github => &GITHUB,
        Source::Annict => &ANNICT,
        Source::Misskey => &MISSKEY,
    }
}

pub(crate) fn cached(source: Source) -> Option<Days> {
    cache_for(source).cached().map(|(days, _, _)| days)
}

pub(crate) async fn load(source: Source) -> Days {
    cache_for(source)
        .load(fetch(source))
        .await
        .map(|(days, _, _)| days)
        .unwrap_or_default()
}

pub(super) async fn fetch(source: Source) -> Option<Days> {
    match source {
        Source::Github => github::activity().await,
        Source::Annict => annict::records::activity().await,
        Source::Misskey => misskey::activity().await,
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
