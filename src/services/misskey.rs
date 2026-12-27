use super::heatmap::{Day, Days};
use chrono::{DateTime, Days as CalendarDays, Utc};
use std::time::SystemTime;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct Profile {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub notes: Option<Vec<Note>>,
    pub emojis: BTreeMap<String, Emoji>,
}

#[derive(Clone, Debug)]
pub struct Emoji {
    url: String,
}

impl Emoji {
    pub fn path(&self, name: &str) -> String {
        let extension = self
            .url
            .split('?')
            .next()
            .and_then(|url| url.rsplit_once('.'))
            .map(|(_, extension)| extension)
            .filter(|extension| {
                matches!(*extension, "png" | "apng" | "gif" | "webp" | "jpg" | "jpeg")
            })
            .unwrap_or("png");
        format!("/img/misskey-emoji/{name}.{extension}")
    }
}

#[derive(Clone)]
pub struct Note {
    pub id: String,
    pub date: String,
    pub text: Option<String>,
    pub warning: Option<String>,
}

static CACHE: Mutex<Option<(Instant, Option<Profile>)>> = Mutex::const_new(None);

fn cache_duration(profile: &Option<Profile>) -> Duration {
    Duration::from_secs(if profile.is_some() { 300 } else { 60 })
}

pub(crate) fn cached() -> Option<Option<Profile>> {
    let cache = CACHE.try_lock().ok()?;
    let (time, profile) = cache.as_ref()?;
    (time.elapsed() < cache_duration(profile)).then(|| profile.clone())
}

pub async fn load() -> Option<Profile> {
    let mut cache = CACHE.lock().await;
    if let Some((time, profile)) = cache.as_ref()
        && time.elapsed() < cache_duration(profile)
    {
        return profile.clone();
    }
    let client = crate::services::http();
    let profile = fetch(client).await;
    *cache = Some((Instant::now(), profile.clone()));
    profile
}

async fn fetch(client: &reqwest::Client) -> Option<Profile> {
    let user = post(
        client,
        "https://misskey.io/api/users/show",
        json!({ "username": "gobo" }),
    )
    .await?;
    if user["username"] != "gobo" || !user["host"].is_null() {
        return None;
    }
    let id = user["id"].as_str()?;
    let notes = post(
        client,
        "https://misskey.io/api/users/notes",
        json!({
            "userId": id, "limit": 20, "includeReplies": false, "includeRenotes": false,
        }),
    )
    .await;
    let notes: Option<Vec<_>> = notes.as_ref().and_then(Value::as_array).map(|notes| {
        notes
            .iter()
            .filter_map(|note| parse_note(note, id))
            .take(5)
            .collect()
    });
    let description = user["description"].as_str().map(str::to_owned);
    let texts = description.iter().map(String::as_str).chain(
        notes
            .iter()
            .flatten()
            .filter_map(|note| note.text.as_deref()),
    );
    let emojis = fetch_emojis(client, texts).await;
    Some(Profile {
        id: id.to_owned(),
        name: user["name"].as_str().map(str::to_owned),
        description,
        notes,
        emojis,
    })
}

async fn fetch_emojis<'a>(
    client: &reqwest::Client,
    texts: impl Iterator<Item = &'a str>,
) -> BTreeMap<String, Emoji> {
    let names: BTreeSet<_> = texts
        .flat_map(|text| {
            let parts: Vec<_> = text.split(':').collect();
            parts
                .windows(3)
                .filter_map(|window| {
                    let name = window[1];
                    (!name.is_empty()
                        && name.len() <= 64
                        && name.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'+' | b'-')
                        }))
                    .then(|| name.to_owned())
                })
                .collect::<Vec<_>>()
        })
        .take(24)
        .collect();
    let mut lookups = tokio::task::JoinSet::new();
    for name in names {
        let client = client.clone();
        lookups.spawn(async move {
            let body = post(
                &client,
                "https://misskey.io/api/emoji",
                json!({ "name": name }),
            )
            .await?;
            let url = reqwest::Url::parse(body["url"].as_str()?).ok()?;
            if url.scheme() != "https" || url.host_str() != Some("media.misskeyusercontent.jp") {
                return None;
            }
            Some((name, Emoji { url: url.into() }))
        });
    }
    let mut emojis = BTreeMap::new();
    while let Some(result) = lookups.join_next().await {
        if let Ok(Some((name, emoji))) = result {
            emojis.insert(name, emoji);
        }
    }
    emojis
}

fn parse_note(note: &Value, owner_id: &str) -> Option<Note> {
    let id = note["id"].as_str()?;
    if note["visibility"] != "public"
        || note["userId"] != owner_id
        || id.is_empty()
        || !id.bytes().all(|byte| byte.is_ascii_alphanumeric())
    {
        return None;
    }
    let date = note["createdAt"].as_str()?.split_once('T')?.0.to_owned();
    let warning = note["cw"].as_str().map(str::to_owned);
    let text = if warning.is_some() {
        None
    } else {
        note["text"].as_str().map(|text| {
            let mut chars = text.chars();
            let excerpt: String = chars.by_ref().take(420).collect();
            if chars.next().is_some() {
                format!("{excerpt}…")
            } else {
                excerpt
            }
        })
    };
    Some(Note {
        id: id.to_owned(),
        date,
        text,
        warning,
    })
}

pub(super) async fn post(client: &reqwest::Client, url: &str, body: Value) -> Option<Value> {
    client
        .post(url)
        .header("User-Agent", "sopi.dev")
        .timeout(Duration::from_secs(4))
        .json(&body)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()
}

pub(crate) async fn emoji_image(name: &str) -> Option<(&'static str, Vec<u8>)> {
    const MAX_BYTES: usize = 2 * 1024 * 1024;
    static IMAGES: OnceLock<reqwest::Client> = OnceLock::new();

    let profile = load().await?;
    let emoji = profile.emojis.get(name)?;
    let client = IMAGES.get_or_init(|| {
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("build Misskey image client")
    });
    let mut response = client
        .get(&emoji.url)
        .header("User-Agent", "sopi.dev")
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .ok()?;
    if !response.status().is_success()
        || response
            .content_length()
            .is_some_and(|length| length > MAX_BYTES as u64)
    {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len() + chunk.len() > MAX_BYTES {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    let mime = match bytes.as_slice() {
        [137, 80, 78, 71, 13, 10, 26, 10, ..] if emoji.url.ends_with(".apng") => "image/apng",
        [137, 80, 78, 71, 13, 10, 26, 10, ..] => "image/png",
        [b'G', b'I', b'F', b'8', b'7' | b'9', b'a', ..] => "image/gif",
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => "image/webp",
        [0xff, 0xd8, 0xff, ..] => "image/jpeg",
        _ => return None,
    };
    Some((mime, bytes))
}

pub(super) async fn activity() -> Option<Days> {
    let profile = load().await?;
    let client = super::http();
    let now = DateTime::<Utc>::from(SystemTime::now());
    let payload = post(
        client, "https://misskey.io/api/charts/user/notes",
        serde_json::json!({ "userId": profile.id, "span": "day", "limit": 365, "offset": now.timestamp_millis() }),
    ).await?;
    let counts = payload["inc"].as_array()?;
    let mut days = Days::new();
    for (offset, count) in counts.iter().take(365).enumerate() {
        let date = now
            .date_naive()
            .checked_sub_days(CalendarDays::new(offset as u64))?;
        let level = match count.as_u64()? {
            0 => 0,
            1 => 1,
            2..=3 => 2,
            4..=7 => 3,
            _ => 4,
        };
        days.insert(
            date.to_string(),
            Day {
                level,
                records: None,
            },
        );
    }
    (!days.is_empty()).then_some(days)
}
