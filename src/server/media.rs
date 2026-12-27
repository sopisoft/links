use crate::links::LinkId;
use crate::media::assets::{ICON_SIZE, OGP_HEIGHT, OGP_WIDTH};
use crate::media::icons::fetch_best_icon;
use crate::media::images::{
    CachedImage, ImageKind, ext_to_kind, render_icon_image, render_ogp_image, resize_square,
    respond_image_with_cache,
};
use crate::media::state::AppState;
use crate::pages::layout::styles_css;
use axum::Extension;
use axum::extract::Path;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, VARY};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use std::sync::Arc;
use std::time::{Duration, Instant};
const FAVICON_FETCH_TIMEOUT: Duration = Duration::from_secs(6);
const ICON_CACHE_CONTROL: &str = "public, max-age=31536000, immutable";
const SITE_FAVICON_CACHE_CONTROL: &str = "public, max-age=86400, stale-while-revalidate=3600";
const DEFAULT_CACHE_CONTROL: &str = "public, max-age=86400";

fn cache_headers(content_type: &'static str, cache_control: &'static str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache_control));
    headers.insert(VARY, HeaderValue::from_static("Accept-Encoding"));
    headers
}

pub async fn styles() -> impl IntoResponse {
    (
        cache_headers("text/css; charset=utf-8", DEFAULT_CACHE_CONTROL),
        styles_css(),
    )
}

pub async fn robots() -> impl IntoResponse {
    (cache_headers("text/plain", DEFAULT_CACHE_CONTROL), "")
}

pub async fn icon_svg() -> impl IntoResponse {
    (
        cache_headers("image/svg+xml", ICON_CACHE_CONTROL),
        crate::media::assets::icon_svg(),
    )
}

pub async fn ogp_svg() -> impl IntoResponse {
    (
        cache_headers("image/svg+xml", DEFAULT_CACHE_CONTROL),
        crate::media::assets::ogp_svg(),
    )
}

pub async fn icon_raster(
    Extension(state): Extension<Arc<AppState>>,
    Path(ext): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(kind) = ext_to_kind(&ext) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut cache = state
        .svgs
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let encoded = cache
        .icon
        .get_or_insert_with(|| CachedImage::new(render_icon_image(ICON_SIZE)))
        .encoded(kind)
        .unwrap_or_else(|| unreachable!("icon encoding should always succeed"));
    respond_image_with_cache(&headers, encoded, ICON_CACHE_CONTROL)
}

pub async fn ogp_raster(
    Extension(state): Extension<Arc<AppState>>,
    Path(ext): Path<String>,
    headers: HeaderMap,
) -> Response {
    let Some(kind) = ext_to_kind(&ext) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut cache = state
        .svgs
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let encoded = cache
        .ogp
        .get_or_insert_with(|| CachedImage::new(render_ogp_image(OGP_WIDTH, OGP_HEIGHT)))
        .encoded(kind)
        .unwrap_or_else(|| unreachable!("ogp encoding should always succeed"));
    respond_image_with_cache(&headers, encoded, DEFAULT_CACHE_CONTROL)
}

pub async fn favicon_ico(
    Extension(state): Extension<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    let mut cache = state
        .svgs
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let encoded = cache
        .icon
        .get_or_insert_with(|| CachedImage::new(render_icon_image(ICON_SIZE)))
        .encoded(ImageKind::Ico)
        .unwrap_or_else(|| unreachable!("ico encoding should always succeed"));
    respond_image_with_cache(&headers, encoded, ICON_CACHE_CONTROL)
}

pub async fn favicon_by_id(
    Extension(state): Extension<Arc<AppState>>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let trimmed = id.trim();
    let Some((id, ext)) = trimmed.rsplit_once('.') else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(kind) = ext_to_kind(ext) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(link_id) = LinkId::parse(id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let now = Instant::now();
    if let Some(response) = cached_favicon(&state, link_id, &headers, kind, now) {
        return response;
    }

    let href = crate::links::find(link_id).href;
    let fetch = tokio::task::spawn_blocking(move || fetch_best_icon(href));
    let image = tokio::time::timeout(FAVICON_FETCH_TIMEOUT, fetch)
        .await
        .ok()
        .and_then(Result::ok)
        .flatten()
        .map(|image| resize_square(image, ICON_SIZE / 2));
    let Some(image) = image else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let mut cache = state
        .favicons
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    cache.insert(link_id, CachedImage::new(image), now);
    drop(cache);

    cached_favicon(&state, link_id, &headers, kind, now)
        .unwrap_or_else(|| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn cached_favicon(
    state: &AppState,
    id: LinkId,
    headers: &HeaderMap,
    kind: ImageKind,
    now: Instant,
) -> Option<Response> {
    let mut map = state
        .favicons
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let entry = map.get_mut(id, now)?;
    let encoded = entry.encoded(kind)?;
    Some(respond_image_with_cache(
        headers,
        encoded,
        SITE_FAVICON_CACHE_CONTROL,
    ))
}

pub async fn misskey_emoji(
    axum::extract::Path(name): axum::extract::Path<String>,
) -> axum::response::Response {
    use axum::{
        http::{StatusCode, header},
        response::IntoResponse,
    };

    let name = name.split_once('.').map_or(name.as_str(), |(name, _)| name);
    match crate::services::misskey::emoji_image(name).await {
        Some((mime, bytes)) => (
            [
                (header::CONTENT_TYPE, mime),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
