mod annict;
mod github;
mod misskey;

use maud::{Html, html};

use crate::{
    links::{Link, LinkId},
    pages::i18n::{Lang, description},
    pages::{back_link, copy, heatmap as calendar},
    services::{
        annict as annict_data, github as github_data,
        heatmap::{self, Source},
        misskey as misskey_data,
    },
};

pub async fn activity(link: &Link, lang: Lang) -> Html {
    let (activity, content) = match link.id {
        LinkId::Github => {
            let (activity, result) =
                tokio::join!(heatmap::load(Source::Github), github_data::load());
            (
                calendar::render(Source::Github, activity, lang),
                github::render(result, lang),
            )
        }
        LinkId::Annict => return annict::render(annict_data::counts::counts().await, lang),
        LinkId::Misskey => {
            let (activity, profile) =
                tokio::join!(heatmap::load(Source::Misskey), misskey_data::load());
            (
                calendar::render(Source::Misskey, activity, lang),
                misskey::render(profile, lang),
            )
        }
        _ => return html! {},
    };
    html! {
        (activity)
        (content)
    }
}

pub fn cached_activity(link: &Link, lang: Lang) -> Option<Html> {
    match link.id {
        LinkId::Github => {
            let activity = calendar::render(Source::Github, heatmap::cached(Source::Github)?, lang);
            let repositories = github::render(Some(github_data::cached()?), lang);
            Some(html! {
                (activity)
                (repositories)
            })
        }
        LinkId::Annict => Some(annict::render(annict_data::counts::cached()?, lang)),
        LinkId::Misskey => {
            let activity =
                calendar::render(Source::Misskey, heatmap::cached(Source::Misskey)?, lang);
            let notes = misskey::render(Some(misskey_data::cached()?), lang);
            Some(html! {
                (activity)
                (notes)
            })
        }
        _ => None,
    }
}

pub fn render(link: &Link, lang: Lang, content: Html) -> Html {
    html! {
        article class="detail" { (profile(link, lang)) (content) }
    }
}

pub(super) fn profile(link: &Link, lang: Lang) -> Html {
    html! {
        (back_link(lang))
        h1 class="service-title" { (link.text) }
        p class="handle" { (link.handle) }
        @if link.id != LinkId::Github {
            p { (description(lang, link.id)) }
        }
        a class="external" href=(link.href) target="_blank" rel="noreferrer" {
            (copy(lang, "Open profile", "プロフィールを開く"))
            span aria-hidden="true" { "↗" }
        }
    }
}
