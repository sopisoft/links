use maud::{Html, html};
use serde_json::Value;

use crate::{
    pages::{copy, i18n::Lang},
    services::misskey::Profile,
};

pub(super) fn render(profile: Option<Profile>, lang: Lang) -> Html {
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
                @if let Some(name) = profile.name {
                    h2 { (name) }
                }
                @if let Some(description) = profile.description {
                    div class="misskey-text" data-mfm { (description) }
                }
                h2 { (copy(lang, "Public notes", "公開ノート")) }
                @match profile.notes {
                    Some(notes) if !notes.is_empty() => {
                        ul class="misskey-note-list" {
                            @for note in notes {
                                li class="misskey-note" {
                                    div class="misskey-note-header" {
                                        time datetime=(&note.date) { (&note.date) }
                                        a   href=(format!("https://misskey.io/notes/{}", note.id))
                                            target="_blank"
                                            rel="noreferrer"
                                        { " ↗" }
                                    }
                                    @if let Some(warning) = note.warning {
                                        p class="misskey-text" {
                                            (copy(lang, "Content warning: ", "閲覧注意："))
                                            (warning)
                                        }
                                    } @else if let Some(text) = note.text {
                                        div class="misskey-text" data-mfm { (text) }
                                    } @else {
                                        p class="notice" {
                                            ({
                                                copy(
                                                    lang,
                                                    "View attachments on Misskey.",
                                                    "添付はMisskeyで確認できます。",
                                                )
                                            })
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Some(_) => {
                        p class="notice" {
                            ({
                                copy(
                                    lang,
                                    "No public notes found.",
                                    "表示できる公開ノートはありません。",
                                )
                            })
                        }
                    }
                    None => {
                        p class="notice" {
                            ({
                                copy(
                                    lang,
                                    "Notes are temporarily unavailable.",
                                    "ノートを一時的に取得できません。",
                                )
                            })
                        }
                    }
                }
            } @else {
                p class="notice" {
                    ({
                        copy(
                            lang,
                            "Misskey data is temporarily unavailable.",
                            "Misskeyのデータを一時的に取得できません。",
                        )
                    })
                }
            }
        }
    }
}
