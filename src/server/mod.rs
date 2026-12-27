pub(crate) mod assets;
mod language;
mod media;
mod pages;
mod security;

use std::sync::Arc;

use axum::{
    Extension, Json, Router,
    http::{StatusCode, header},
    middleware,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use tower_http::compression::{CompressionLayer, predicate::NotForContentType};

use crate::{
    links::{self, LinkId},
    media::state::AppState,
    services::github,
};

use pages::Page;

pub fn router() -> Router {
    let mut router = Router::new()
        .route("/", get(pages::entry).layer(Extension(Page::Home)))
        .route(
            "/settings",
            get(pages::entry).layer(Extension(Page::Settings)),
        )
        .route("/settings/language", post(language::save));
    for link in links::published() {
        router = router.route(
            link.path,
            get(pages::entry).layer(Extension(Page::Service(link))),
        );
    }
    router
        .route(
            "/github/repositories",
            get(pages::entry).layer(Extension(Page::Service(links::find(LinkId::Github)))),
        )
        .route(
            "/annict/genres",
            get(pages::entry).layer(Extension(Page::Genres(None))),
        )
        .route("/annict/genres/{genre}", get(pages::genre))
        .route(
            "/annict/stats",
            get(pages::entry).layer(Extension(Page::Stats)),
        )
        .route("/assets/app/{name}", get(assets::serve))
        .route("/assets/styles.css", get(media::styles))
        .route("/robots.txt", get(media::robots))
        .route("/icon.svg", get(media::icon_svg))
        .route("/ogp.svg", get(media::ogp_svg))
        .route("/favicon.ico", get(media::favicon_ico))
        .route("/icon.{ext}", get(media::icon_raster))
        .route("/ogp.{ext}", get(media::ogp_raster))
        .route("/img/{id}", get(media::favicon_by_id))
        .route("/img/misskey-emoji/{name}", get(media::misskey_emoji))
        .nest(
            "/api",
            Router::new()
                .route("/apps", get(apps))
                .route("/apps/github/repositories", get(repositories))
                .fallback(|| async { StatusCode::NOT_FOUND }),
        )
        .layer(Extension(Arc::new(AppState::default())))
        .layer(middleware::from_fn(security::security_headers))
        .layer(CompressionLayer::new().compress_when(NotForContentType::IMAGES))
}

async fn apps() -> Json<Vec<Value>> {
    Json(
        links::published()
            .map(|link| {
                json!({
                    "id": link.id.as_str(), "label": link.text, "handle": link.handle,
                    "url": link.href, "path": link.path, "tabs": []
                })
            })
            .collect(),
    )
}

async fn repositories() -> Response {
    match github::load().await {
        Some(result) => Json(json!({
            "data": result.entries.as_ref(), "fetchedAt": result.fetched_at, "stale": result.stale
        }))
        .into_response(),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            [(header::RETRY_AFTER, "30")],
        )
            .into_response(),
    }
}
