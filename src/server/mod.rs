pub mod routes;

use axum::{
    Json, Router,
    extract::Path,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};

use crate::{
    frontend,
    links::{LINKS, LinkId},
    services::{github, misskey},
};

pub fn service_path(id: LinkId) -> &'static str {
    match id {
        LinkId::Twitter => "/twitter",
        LinkId::Github => "/github",
        LinkId::Misskey => "/misskey",
        LinkId::Annict => "/annict",
        LinkId::Mixi => "/mixi",
        LinkId::Discord => "/discord",
        LinkId::Bluesky => "/bluesky",
    }
}

pub fn router(mut router: Router) -> Router {
    router = router
        .route("/", get(routes::index))
        .route("/settings", get(routes::index))
        .route("/settings/language", post(routes::set_language));
    for link in LINKS.iter().filter(|link| link.id != LinkId::Bluesky) {
        router = router.route(service_path(link.id), get(routes::index));
    }
    router
        .route("/github/repositories", get(routes::index))
        .route("/annict/genres", get(routes::index))
        .route("/annict/genres/{genre}", get(routes::index))
        .route("/annict/stats", get(routes::index))
        .route("/img/misskey-emoji/{name}", get(misskey::emoji))
        .route(
            "/x",
            get(|| async { axum::response::Redirect::permanent("/twitter") }),
        )
        .route(
            "/github/activity",
            get(|| async { axum::response::Redirect::permanent("/github") }),
        )
}

pub fn api_router() -> Router {
    Router::new().nest(
        "/api",
        Router::new()
            .route("/apps", get(apps))
            .route("/apps/github/repositories", get(github::api))
            .fallback(|| async { StatusCode::NOT_FOUND }),
    )
}

async fn apps() -> Json<Vec<Value>> {
    Json(LINKS.iter().filter(|link| link.id != LinkId::Bluesky).map(|link| {
        let path = service_path(link.id);
        json!({
            "id": link.id.as_str(), "label": if link.id == LinkId::Twitter { "X" } else { link.text },
            "handle": link.handle, "url": link.href, "path": path, "tabs": []
        })
    }).collect())
}

pub async fn asset(Path(name): Path<String>) -> Response {
    match frontend::asset(&name) {
        Some((mime, bytes)) => (
            [
                (header::CONTENT_TYPE, mime),
                (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            ],
            bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
