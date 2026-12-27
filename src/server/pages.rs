use std::collections::HashMap;

use axum::{
    Extension,
    extract::{Path, Query},
    http::{HeaderMap, HeaderValue, Uri, header},
    response::{Html, IntoResponse, Response},
};
use maud::html;

use crate::{
    links::{Link, LinkId},
    pages::{self, PageData, copy, i18n::Lang, layout::Navigation},
};

#[derive(Clone)]
pub(super) enum Page {
    Home,
    Settings,
    Service(&'static Link),
    Genres(Option<String>),
    Stats,
}

impl Page {
    fn title(&self, lang: Lang) -> &str {
        match self {
            Self::Home => "sopi.dev",
            Self::Settings => copy(lang, "Settings", "設定"),
            Self::Service(link) => link.text,
            Self::Genres(_) => copy(lang, "Annict genres", "Annict ジャンル"),
            Self::Stats => copy(lang, "Watch statistics", "視聴統計"),
        }
    }

    fn annict_tab(&self) -> Option<pages::annict_tabs::Tab> {
        use pages::annict_tabs::Tab;
        match self {
            Self::Service(link) if link.id == LinkId::Annict => Some(Tab::Overview),
            Self::Genres(_) => Some(Tab::Genres),
            Self::Stats => Some(Tab::Statistics),
            _ => None,
        }
    }

    fn external(&self) -> bool {
        match self {
            Self::Service(link) => {
                matches!(link.id, LinkId::Annict | LinkId::Github | LinkId::Misskey)
            }
            Self::Genres(_) | Self::Stats => true,
            _ => false,
        }
    }

    fn cached_content(&self, lang: Lang) -> Option<maud::Html> {
        match self {
            Self::Service(link) => pages::service::cached_activity(link, lang),
            Self::Genres(slug) => pages::genres::cached(lang, slug.as_deref()),
            Self::Stats => pages::annict_stats::cached(lang),
            _ => None,
        }
    }

    async fn content(&self, lang: Lang) -> maud::Html {
        match self {
            Self::Service(link) => pages::service::activity(link, lang).await,
            Self::Genres(slug) => pages::genres::render(lang, slug.as_deref()).await,
            Self::Stats => pages::annict_stats::render(lang).await,
            _ => html! {},
        }
    }
}

pub(super) async fn entry(
    Extension(page): Extension<Page>,
    uri: Uri,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    respond(page, uri, headers, query).await
}

pub(super) async fn genre(
    Path(slug): Path<String>,
    uri: Uri,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    respond(Page::Genres(Some(slug)), uri, headers, query).await
}

async fn respond(
    page: Page,
    uri: Uri,
    headers: HeaderMap,
    query: HashMap<String, String>,
) -> Response {
    let data = PageData::from_headers(&headers);
    let lang = data.lang;
    let mode = query.get("content").map(String::as_str);
    let tab = page.annict_tab();
    let calendar_only = mode == Some("calendar") && tab == Some(pages::annict_tabs::Tab::Overview);
    let fragment = page.external() && mode == Some("1");
    let bootstrapped = super::assets::ENTRY.is_some();

    let mut deferred = false;
    let markup = if calendar_only {
        pages::annict_tabs::calendar(lang).await.into_string()
    } else if fragment {
        page.content(lang).await.into_string()
    } else {
        let content = if !page.external() {
            html! {}
        } else if let Some(cached) = page.cached_content(lang) {
            cached
        } else if !bootstrapped {
            page.content(lang).await
        } else {
            deferred = true;
            pages::layout::loading(&format!("{}?content=1", uri.path()), lang)
        };

        let (navigation, body) = match page {
            Page::Home => (Navigation::Home, pages::render_home(lang)),
            Page::Settings => (
                Navigation::Settings,
                pages::render_settings(lang, data.preferred_lang),
            ),
            Page::Service(link) if tab.is_none() => (
                Navigation::Other,
                pages::service::render(link, lang, content),
            ),
            _ => (Navigation::Other, content),
        };
        let title = match navigation {
            Navigation::Home => page.title(lang).to_owned(),
            _ => format!("{} — sopi.dev", page.title(lang)),
        };
        let body = if let Some(tab) = tab {
            let calendar = if let Some(cached) = pages::annict_tabs::cached_calendar(lang) {
                cached
            } else if !bootstrapped {
                pages::annict_tabs::calendar(lang).await
            } else {
                deferred = true;
                pages::layout::loading("/annict?content=calendar", lang)
            };
            let heading = match &page {
                Page::Genres(slug) => Some(pages::genres::heading(slug.as_deref(), lang)),
                Page::Stats => Some(copy(lang, "Watch statistics", "視聴統計")),
                _ => None,
            };
            pages::annict_tabs::render(tab, lang, calendar, heading, body)
        } else {
            body
        };
        pages::layout::render(lang, &data.og_image, &title, navigation, body)
    };

    let mut response = Html(markup).into_response();
    let cache_control = if deferred
        || calendar_only
        || fragment
        || matches!(page, Page::Settings)
        || data.has_language_preference()
    {
        "private, no-store"
    } else {
        "public, max-age=0, s-maxage=60, stale-while-revalidate=30"
    };
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(cache_control),
    );
    response.headers_mut().insert(
        header::VARY,
        HeaderValue::from_static("Cookie, Accept-Language, Accept-Encoding"),
    );
    response
}
