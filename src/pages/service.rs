use maud::{Html, html};
use serde_json::Value;

use crate::{
    links::{Link, LinkId},
    pages::i18n::{Lang, description},
    pages::{back_link, copy, label},
    services::{
        annict, github,
        heatmap::{self, Source},
        misskey,
    },
};

pub async fn render(link: &Link, lang: Lang) -> Html {
    let (activity, content) = match link.id {
        LinkId::Github => {
            let (activity, result) =
                tokio::join!(heatmap::render(Source::Github, lang), github::load());
            (Some(activity), Some(repository_list(result, lang)))
        }
        LinkId::Annict => {
            let (activity, counts) =
                tokio::join!(heatmap::render(Source::Annict, lang), annict::counts());
            (Some(activity), Some(annict_counts(counts, lang)))
        }
        LinkId::Misskey => {
            let (activity, profile) =
                tokio::join!(heatmap::render(Source::Misskey, lang), misskey::load());
            (Some(activity), Some(misskey_content(profile, lang)))
        }
        _ => (None, None),
    };
    html! {
        article class="detail" {
            (back_link(lang))
            h1 { (label(link)) }
            p class="handle" { (link.handle) }
            @if link.id != LinkId::Github {
                p { (description(lang, link.id)) }
            }
            a class="external" href=(link.href) target="_blank" rel="noreferrer" {
                (copy(lang, "Open profile", "プロフィールを開く")) span aria-hidden="true" { "↗" }
            }
            @if let Some(activity) = activity { (activity) }
            @if let Some(content) = content { (content) }
            @if link.id == LinkId::Annict {
                div class="annict-links" {
                    a class="external" href="/annict/genres" {
                        (copy(lang, "Genres", "ジャンル")) span aria-hidden="true" { "→" }
                    }
                    a class="external" href="/annict/stats" {
                        (copy(lang, "Watch statistics", "視聴統計")) span aria-hidden="true" { "→" }
                    }
                }
            }
        }
    }
}

fn repository_list(result: Option<Value>, lang: Lang) -> Html {
    html! {
        section class="repositories" {
            h2 { (copy(lang, "Repositories", "リポジトリ")) }
            @if let Some(result) = result {
                @if result["stale"].as_bool() == Some(true) {
                    p class="notice" { (copy(lang, "Showing saved data.", "保存済みの情報を表示しています。")) }
                }
                @let entries = result["data"].as_array().map_or(&[][..], Vec::as_slice);
                @if entries.is_empty() {
                    p class="notice" { (copy(lang, "No public repositories.", "公開リポジトリはありません。")) }
                } @else {
                    ul class="repository-grid" {
                        @for item in entries {
                            @if let (Some(name), Some(url)) = (
                                item["name"].as_str(),
                                item["url"].as_str().filter(|url| url.starts_with("https://github.com/")),
                            ) {
                                li {
                                    a class="repository-card" href=(url) target="_blank" rel="noreferrer" {
                                        strong { (name) }
                                        span class="repository-arrow" aria-hidden="true" { "↗" }
                                        p {
                                            @if let Some(summary) = item["description"].as_str() { (summary) }
                                        }
                                        small {
                                            (item["language"].as_str().unwrap_or("—"))
                                            " · ★ " (item["stars"].as_u64().unwrap_or_default())
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } @else {
                p class="notice" { (copy(lang, "GitHub data is temporarily unavailable.", "GitHubのデータを一時的に取得できません。")) }
                a href="/github" { (copy(lang, "Try again", "再試行")) }
            }
        }
    }
}

fn annict_counts(counts: annict::Counts, lang: Lang) -> Html {
    html! {
        dl class="service-stats" {
            @for (title, count) in [
                (copy(lang, "Currently watching", "視聴中のアニメ"), counts.watching),
                (copy(lang, "Watched anime", "視聴済みのアニメ"), counts.watched),
                (copy(lang, "Logged episodes", "記録したエピソード"), counts.records),
            ] {
                div {
                    dt { (title) }
                    dd {
                        @if let Some(count) = count { (count) } @else { "—" }
                    }
                }
            }
        }
    }
}

fn misskey_content(profile: Option<misskey::Profile>, lang: Lang) -> Html {
    let emoji_urls = profile.as_ref().map(|profile| {
        let map: serde_json::Map<_, _> = profile
            .emojis
            .iter()
            .map(|(name, emoji)| (name.clone(), serde_json::json!({ "url": emoji.path(name) })))
            .collect();
        Value::Object(map).to_string()
    });
    html! {
        section class="misskey-notes" data-emoji-map=[emoji_urls] {
            @if let Some(profile) = profile {
                @if let Some(name) = profile.name { h2 { (name) } }
                @if let Some(description) = profile.description { div class="misskey-text" data-mfm { (description) } }
                h2 { (copy(lang, "Public notes", "公開ノート")) }
                @match profile.notes {
                    Some(notes) if !notes.is_empty() => {
                        ul class="misskey-note-list" {
                            @for note in notes {
                                li class="misskey-note" {
                                    div class="misskey-note-header" {
                                        time datetime=(&note.date) { (&note.date) }
                                        a href=(format!("https://misskey.io/notes/{}", note.id)) target="_blank" rel="noreferrer" { " ↗" }
                                    }
                                    @if let Some(warning) = note.warning {
                                        p class="misskey-text" { (copy(lang, "Content warning: ", "閲覧注意：")) (warning) }
                                    } @else if let Some(text) = note.text {
                                        div class="misskey-text" data-mfm { (text) }
                                    } @else {
                                        p class="notice" { (copy(lang, "View attachments on Misskey.", "添付はMisskeyで確認できます。")) }
                                    }
                                }
                            }
                        }
                    }
                    Some(_) => { p class="notice" { (copy(lang, "No public notes found.", "表示できる公開ノートはありません。")) } }
                    None => { p class="notice" { (copy(lang, "Notes are temporarily unavailable.", "ノートを一時的に取得できません。")) } }
                }
            } @else {
                p class="notice" { (copy(lang, "Misskey data is temporarily unavailable.", "Misskeyのデータを一時的に取得できません。")) }
            }
        }
    }
}
