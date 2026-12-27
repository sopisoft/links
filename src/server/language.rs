use std::collections::HashMap;

use axum::{
    Form,
    http::{
        HeaderMap, HeaderValue, StatusCode,
        header::{ACCEPT, CACHE_CONTROL, SET_COOKIE},
    },
    response::{IntoResponse, Redirect, Response},
};

use crate::pages::i18n::LANGUAGE_COOKIE;

pub(super) async fn save(
    headers: HeaderMap,
    Form(input): Form<HashMap<String, String>>,
) -> Response {
    let (value, max_age) = match input.get("language").map(String::as_str) {
        Some(language @ ("ja" | "en")) => (language, 31_536_000),
        Some("system") => ("", 0),
        _ => return StatusCode::BAD_REQUEST.into_response(),
    };
    let loopback = headers
        .get("host")
        .and_then(|value| value.to_str().ok())
        .and_then(|host| host.parse::<axum::http::uri::Authority>().ok())
        .is_some_and(|authority| matches!(authority.host(), "localhost" | "127.0.0.1" | "[::1]"));
    let https = headers
        .get("x-forwarded-proto")
        .is_some_and(|value| value == "https");
    let secure = if loopback && !https { "" } else { "; Secure" };
    let cookie = format!(
        "{LANGUAGE_COOKIE}={value}; Path=/; Max-Age={max_age}; HttpOnly; SameSite=Lax{secure}"
    );
    let mut response = if headers
        .get(ACCEPT)
        .is_some_and(|value| value == "application/json")
    {
        StatusCode::NO_CONTENT.into_response()
    } else {
        Redirect::to("/settings").into_response()
    };
    response.headers_mut().insert(
        SET_COOKIE,
        HeaderValue::from_str(&cookie).expect("valid language cookie"),
    );
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}
