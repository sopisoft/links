pub mod annict;
pub mod github;
pub mod heatmap;
pub mod misskey;

fn http() -> &'static reqwest::Client {
    static CLIENT: std::sync::OnceLock<reqwest::Client> = std::sync::OnceLock::new();
    CLIENT.get_or_init(reqwest::Client::new)
}

mod cache;

pub async fn start_cache() {
    if let Some(dir) = std::env::var_os("SERVICE_CACHE_DIR").filter(|dir| !dir.is_empty())
        && let Err(error) = tokio::fs::create_dir_all(dir).await
    {
        eprintln!("could not create service cache directory: {error}");
    }

    tokio::join!(
        github::CACHE.restore(),
        misskey::CACHE.restore(),
        heatmap::GITHUB.restore(),
        heatmap::ANNICT.restore(),
        heatmap::MISSKEY.restore(),
        annict::counts::CACHE.restore(),
        annict::library::CACHE.restore(),
        annict::genres::CACHE.restore(),
    );

    tokio::spawn(async {
        use heatmap::Source;
        use std::time::Duration;

        loop {
            tokio::join!(
                github::CACHE.refresh(github::fetch()),
                misskey::CACHE.refresh(misskey::fetch_profile()),
                heatmap::GITHUB.refresh(heatmap::fetch(Source::Github)),
                heatmap::ANNICT.refresh(heatmap::fetch(Source::Annict)),
                heatmap::MISSKEY.refresh(heatmap::fetch(Source::Misskey)),
                annict::counts::CACHE.refresh(annict::counts::fetch()),
                async {
                    annict::library::CACHE
                        .refresh(annict::library::fetch_snapshot())
                        .await;
                    annict::genres::CACHE
                        .refresh(annict::genres::fetch_snapshot())
                        .await;
                },
            );
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}
