use axum::{
    body::Body,
    http::{HeaderMap, HeaderName, HeaderValue, Request},
    middleware::Next,
    response::Response,
};

pub async fn security_headers(request: Request<Body>, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    let nonce = "nonce-".to_string() + &nanoid::nanoid!(16);
    insert_if_missing(
        headers,
        "content-security-policy",
        format!(
            "default-src 'none'; form-action 'self'; connect-src 'self'; img-src 'self' https://s4.anilist.co; style-src 'self'; font-src 'self'; script-src 'self' '{nonce}';",
            nonce = nonce
        )
        .as_str(),
    );
    insert_if_missing(
        headers,
        "referrer-policy",
        "strict-origin-when-cross-origin",
    );
    insert_if_missing(headers, "x-content-type-options", "nosniff");
    insert_if_missing(headers, "x-frame-options", "DENY");
    insert_if_missing(
        headers,
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), interest-cohort=()",
    );
    insert_if_missing(headers, "cross-origin-opener-policy", "same-origin");
    insert_if_missing(headers, "cross-origin-resource-policy", "same-origin");
    response
}

fn insert_if_missing(headers: &mut HeaderMap, name: &str, value: &str) {
    if headers.contains_key(name) {
        return;
    }
    let Ok(name) = HeaderName::from_lowercase(name.as_bytes()) else {
        return;
    };
    let Ok(value) = HeaderValue::from_str(value) else {
        return;
    };
    headers.insert(name, value);
}
