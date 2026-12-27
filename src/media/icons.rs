use std::sync::OnceLock;
use std::time::Duration;

use reqwest::{Client, Url};
use scraper::{Html, Selector};
use tokio::time::{Instant, timeout_at};

use crate::media::images::to_rgba;

const MAX_ICON_BYTES: usize = 1_500_000;
const MAX_HTML_BYTES: usize = 512_000;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(3);
const HTML_TIMEOUT: Duration = Duration::from_secs(2);
const FETCH_BUDGET: Duration = Duration::from_secs(6);
const MAX_ICON_CANDIDATES: usize = 16;
const COMMON_ICON_PATHS: [(&str, u32); 5] = [
    ("/apple-touch-icon.png", 180),
    ("/apple-touch-icon-precomposed.png", 180),
    ("/favicon.png", 64),
    ("/favicon.ico", 64),
    ("/favicon-32x32.png", 32),
];
const HTML_ACCEPT: &str = "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8";
const IMAGE_ACCEPT: &str = "image/avif,image/webp,image/png,image/*;q=0.8,*/*;q=0.5";

fn build_client() -> Result<Client, reqwest::Error> {
    Client::builder()
        .http1_only()
        .redirect(reqwest::redirect::Policy::limited(3))
        .user_agent("links-bot/1.0")
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(3))
        .no_proxy()
        .build()
}

pub async fn fetch_best_icon(link: &str, display_size: u32) -> Option<image::RgbaImage> {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    if CLIENT.get().is_none() {
        let _ = CLIENT.set(build_client().ok()?);
    }
    let client = CLIENT.get()?;
    let target = Url::parse(link).ok()?;
    if !is_http(&target) {
        return None;
    }
    let origin = target.join("/").ok()?;
    let deadline = Instant::now() + FETCH_BUDGET;
    let html = fetch_html(client, &target).await;
    let candidates = collect_icon_candidates(&target, &origin, html.as_deref());
    let mut best: Option<FetchedIcon> = None;
    for candidate in candidates.into_iter().take(MAX_ICON_CANDIDATES) {
        let Ok(result) = timeout_at(deadline, fetch_icon(client, &candidate.url)).await else {
            break;
        };
        let Some(icon) = result else {
            continue;
        };
        if icon.image.width().min(icon.image.height()) >= display_size {
            return Some(icon.image);
        }
        let replace = best.as_ref().is_none_or(|current| icon.size > current.size);
        if replace {
            best = Some(icon);
        }
    }
    best.map(|icon| icon.image)
}

#[derive(Clone, Debug)]
struct IconCandidate {
    url: Url,
    hint: u32,
    order: usize,
}

struct FetchedIcon {
    image: image::RgbaImage,
    size: u32,
}

fn collect_icon_candidates(base: &Url, origin: &Url, html: Option<&str>) -> Vec<IconCandidate> {
    let mut out = Vec::new();
    let mut order = 0;
    if let Some(html) = html {
        static LINKS: OnceLock<Selector> = OnceLock::new();
        let selector = LINKS.get_or_init(|| Selector::parse("link[rel][href]").unwrap());
        let document = Html::parse_document(html);
        for link in document.select(selector) {
            let attributes = link.value();
            let rel = attributes.attr("rel").unwrap_or_default();
            let href = attributes.attr("href").unwrap_or_default();
            if !rel_is_icon(rel) || is_svg_hint(attributes.attr("type"), href) {
                continue;
            }
            let Some(url) = resolve_icon_url(base, origin, href) else {
                continue;
            };
            let hint = attributes.attr("sizes").and_then(parse_sizes).unwrap_or(0);
            push_unique(&mut out, IconCandidate { url, hint, order });
            order += 1;
        }
    }

    out.sort_by(|a, b| b.hint.cmp(&a.hint).then_with(|| a.order.cmp(&b.order)));
    for (path, hint) in COMMON_ICON_PATHS {
        if let Ok(url) = origin.join(path) {
            push_unique(&mut out, IconCandidate { url, hint, order });
        }
        order += 1;
    }

    out
}

fn push_unique(out: &mut Vec<IconCandidate>, candidate: IconCandidate) {
    if let Some(existing) = out
        .iter_mut()
        .find(|existing| existing.url == candidate.url)
    {
        existing.hint = existing.hint.max(candidate.hint);
    } else {
        out.push(candidate);
    }
}

fn rel_is_icon(rel: &str) -> bool {
    rel.split_ascii_whitespace().any(|token| {
        [
            "icon",
            "apple-touch-icon",
            "apple-touch-icon-precomposed",
            "fluid-icon",
            "shortcut",
        ]
        .iter()
        .any(|rel| token.eq_ignore_ascii_case(rel))
    })
}

fn parse_sizes(value: &str) -> Option<u32> {
    let mut best: Option<u32> = None;
    for token in value.split_ascii_whitespace() {
        let Some((w, h)) = token.split_once(['x', 'X']) else {
            continue;
        };
        let Ok(width) = w.parse::<u32>() else {
            continue;
        };
        let Ok(height) = h.parse::<u32>() else {
            continue;
        };
        let size = width.max(height);
        best = Some(best.map_or(size, |current| current.max(size)));
    }
    best
}

fn resolve_icon_url(base: &Url, origin: &Url, href: &str) -> Option<Url> {
    let trimmed = href.trim();
    if trimmed.is_empty() {
        return None;
    }
    let url = base.join(trimmed).ok()?;
    if same_site(origin, &url) {
        Some(url)
    } else {
        None
    }
}

fn same_site(base: &Url, other: &Url) -> bool {
    let Some(base_host) = base.host_str() else {
        return false;
    };
    let Some(other_host) = other.host_str() else {
        return false;
    };
    let host_ok = other_host == base_host || other_host.ends_with(&format!(".{base_host}"));
    base.scheme() == other.scheme()
        && base.port_or_known_default() == other.port_or_known_default()
        && host_ok
}

fn is_svg_hint(kind: Option<&str>, href: &str) -> bool {
    if let Some(kind) = kind
        && kind.contains("svg")
    {
        return true;
    }
    href.ends_with(".svg") || href.ends_with(".svgz")
}

async fn fetch_html(client: &Client, url: &Url) -> Option<String> {
    let (bytes, content_type) =
        fetch_bytes(client, url, HTML_ACCEPT, HTML_TIMEOUT, MAX_HTML_BYTES).await?;
    if let Some(content_type) = content_type
        && !(content_type.contains("text/html") || content_type.contains("application/xhtml"))
    {
        return None;
    }
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

async fn fetch_icon(client: &Client, url: &Url) -> Option<FetchedIcon> {
    let (bytes, content_type) =
        fetch_bytes(client, url, IMAGE_ACCEPT, REQUEST_TIMEOUT, MAX_ICON_BYTES).await?;
    let content_type = content_type.unwrap_or_default();
    if is_svg_hint(Some(content_type.as_str()), url.path()) {
        return None;
    }
    let decoded = image::load_from_memory(&bytes).ok()?;
    let size = decoded.width().max(decoded.height());
    Some(FetchedIcon {
        image: to_rgba(decoded),
        size,
    })
}

async fn fetch_bytes(
    client: &Client,
    url: &Url,
    accept: &str,
    timeout: Duration,
    limit: usize,
) -> Option<(Vec<u8>, Option<String>)> {
    let mut res = client
        .get(url.clone())
        .header("accept", accept)
        .header("accept-encoding", "identity")
        .timeout(timeout)
        .send()
        .await
        .ok()?;
    if !res.status().is_success() {
        return None;
    }
    if let Some(length) = res.content_length()
        && length > limit as u64
    {
        return None;
    }
    let content_type = res
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.split(';').next().unwrap_or(value).trim().to_string());
    let mut bytes = Vec::new();
    while let Some(chunk) = res.chunk().await.ok()? {
        if chunk.len() > limit - bytes.len() {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    (!bytes.is_empty()).then_some((bytes, content_type))
}

fn is_http(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
}

#[cfg(test)]
mod tests {
    use super::collect_icon_candidates;
    use reqwest::Url;

    #[test]
    fn parses_icon_link_candidates() {
        let base = Url::parse("https://example.com/profile").unwrap();
        let origin = base.join("/").unwrap();
        let html = r#"
            <html>
              <head>
                <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
                <link rel="apple-touch-icon" href="/assets/icon-v2.png?theme=light&amp;size=192" sizes="192x192" />
              </head>
            </html>
        "#;
        let candidates = collect_icon_candidates(&base, &origin, Some(html));
        assert!(
            !candidates
                .iter()
                .any(|c| c.url.as_str() == "https://example.com/favicon.svg")
        );
        assert!(candidates.iter().any(|c| c.url.as_str()
            == "https://example.com/assets/icon-v2.png?theme=light&size=192"
            && c.hint == 192));
    }

    #[test]
    fn ignores_cross_site_icons() {
        let base = Url::parse("https://example.com/profile").unwrap();
        let origin = base.join("/").unwrap();
        let html = r#"
            <link rel="icon" href="https://cdn.other.com/icon.png" />
        "#;
        let candidates = collect_icon_candidates(&base, &origin, Some(html));
        assert!(
            !candidates
                .iter()
                .any(|c| c.url.as_str() == "https://cdn.other.com/icon.png")
        );
    }
}
