use std::{
    future::Future,
    path::PathBuf,
    sync::RwLock,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tokio::{fs, sync::Mutex, time::Instant};

const FRESH_FOR: Duration = Duration::from_secs(12 * 60 * 60);
const KEEP_FOR: Duration = Duration::from_secs(7 * 86_400);
const RETRY_AFTER: Duration = Duration::from_secs(300);

#[derive(Deserialize, Serialize)]
struct Entry<T> {
    fetched_at: u64,
    value: T,
}

pub(super) struct Cache<T> {
    name: &'static str,
    entry: RwLock<Option<Entry<T>>>,
    retry_at: Mutex<Option<Instant>>,
}

impl<T: Clone + Serialize + DeserializeOwned> Cache<T> {
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            entry: RwLock::new(None),
            retry_at: Mutex::const_new(None),
        }
    }

    pub fn cached(&self) -> Option<(T, u64, bool)> {
        let entry = self.entry.read().unwrap();
        let entry = entry.as_ref()?;
        let age = timestamp().saturating_sub(entry.fetched_at);
        (age < KEEP_FOR.as_secs()).then(|| {
            (
                entry.value.clone(),
                entry.fetched_at,
                age >= FRESH_FOR.as_secs(),
            )
        })
    }

    pub async fn load(&self, fetch: impl Future<Output = Option<T>>) -> Option<(T, u64, bool)> {
        if let Some(entry) = self.cached() {
            return Some(entry);
        }
        self.refresh(fetch).await;
        self.cached()
    }

    pub async fn refresh(&self, fetch: impl Future<Output = Option<T>>) {
        let mut retry_at = self.retry_at.lock().await;
        if self
            .entry
            .read()
            .unwrap()
            .as_ref()
            .is_some_and(|entry| timestamp().saturating_sub(entry.fetched_at) < FRESH_FOR.as_secs())
            || retry_at.is_some_and(|time| time > Instant::now())
        {
            return;
        }

        let Some(value) = fetch.await else {
            *retry_at = Some(Instant::now() + RETRY_AFTER);
            return;
        };
        let entry = Entry {
            fetched_at: timestamp(),
            value,
        };
        let snapshot = self
            .path()
            .and_then(|path| Some((path, serde_json::to_vec(&entry).ok()?)));
        *self.entry.write().unwrap() = Some(entry);
        *retry_at = None;
        if let Some((path, bytes)) = snapshot {
            let temp = path.with_extension(format!("{}.tmp", nanoid::nanoid!()));
            let result = async {
                fs::write(&temp, bytes).await?;
                fs::rename(&temp, path).await
            }
            .await;
            if let Err(error) = result {
                eprintln!("could not save service cache {}: {error}", self.name);
                let _ = fs::remove_file(temp).await;
            }
        }
    }

    pub async fn restore(&self) {
        let Some(path) = self.path() else { return };
        let Ok(bytes) = fs::read(path).await else {
            return;
        };
        if let Ok(entry) = serde_json::from_slice(&bytes) {
            *self.entry.write().unwrap() = Some(entry);
        }
    }

    fn path(&self) -> Option<PathBuf> {
        let dir = std::env::var_os("SERVICE_CACHE_DIR").filter(|dir| !dir.is_empty())?;
        Some(PathBuf::from(dir).join(self.name).with_extension("json"))
    }
}

fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn stale_data_is_served_during_refresh_and_kept_on_error() {
        let cache = Cache::new("cache-test");
        let fetched_at = timestamp() - FRESH_FOR.as_secs() - 1;
        *cache.entry.write().unwrap() = Some(Entry {
            fetched_at,
            value: 42,
        });

        cache
            .refresh(async {
                assert_eq!(
                    cache.load(std::future::pending()).await,
                    Some((42, fetched_at, true))
                );
                None
            })
            .await;
        assert_eq!(cache.cached(), Some((42, fetched_at, true)));
        cache
            .refresh(async { panic!("failed requests should be throttled") })
            .await;
    }
}
