use maud::{Html, html};

use crate::{
    pages::{copy, i18n::Lang},
    services::genres::{self, Genre, Preview},
};

pub async fn render(lang: Lang, slug: Option<&str>) -> Html {
    let result = genres::load().await;
    if let Some(slug) = slug {
        return details(
            lang,
            result
                .as_deref()
                .and_then(|genres| genres.iter().find(|genre| genre.slug() == slug)),
        );
    }
    html! {
        article class="detail genre-page" {
            a class="back" href="/annict" { span aria-hidden="true" { "←" } "Annict" }
            h1 { (copy(lang, "Genres", "ジャンル")) }
            @if let Some(genres) = result.filter(|genres| !genres.is_empty()) {
                ul class="genre-list" {
                    @for genre in genres.iter() {
                        li class="genre-card" {
                            a class="genre-card-link" href=(format!("/annict/genres/{}", genre.slug())) {
                                div class="genre-card-heading" {
                                    h2 { (genre_label(&genre.name, lang)) }
                                    span { (genre.count) (copy(lang, " anime", "作品")) " →" }
                                }
                                div class="genre-previews" {
                                    @for work in genre.works.iter().take(3) {
                                        span { (poster(work)) }
                                    }
                                }
                            }
                        }
                    }
                }
            } @else {
                p class="notice" { (copy(lang, "Genres are temporarily unavailable.", "ジャンルを一時的に表示できません。")) }
                a href="/annict/genres" { (copy(lang, "Try again", "再試行")) }
            }
        }
    }
}

fn details(lang: Lang, genre: Option<&Genre>) -> Html {
    html! {
        article class="detail genre-page" {
            a class="back" href="/annict/genres" { span aria-hidden="true" { "←" } (copy(lang, "Genres", "ジャンル")) }
            @if let Some(genre) = genre {
                h1 { (genre_label(&genre.name, lang)) }
                p class="notice" { (genre.count) (copy(lang, " anime", "作品")) }
                ul class="genre-works" {
                    @for work in &genre.works {
                        li {
                            a href=(format!("https://annict.com/works/{}", work.id)) target="_blank" rel="noreferrer" {
                                (poster(work))
                            }
                        }
                    }
                }
            } @else {
                h1 { (copy(lang, "Genre unavailable", "ジャンルを表示できません")) }
            }
        }
    }
}

fn poster(work: &Preview) -> Html {
    html! {
        span class="genre-cover" {
            @if let Some(cover) = &work.cover {
                @let srcset = work.cover_2x.as_ref().map(|large| format!("{cover} 1x, {large} 2x"));
                img src=(cover) srcset=[srcset] alt="" width="120" height="168" loading="lazy" decoding="async" referrerpolicy="no-referrer";
            }
        }
        span class="genre-work-title" { (&work.title) }
    }
}

pub(super) fn genre_label(name: &str, lang: Lang) -> &str {
    if lang == Lang::En {
        return name;
    }
    match name {
        "Action" => "アクション",
        "Adventure" => "冒険",
        "Comedy" => "コメディ",
        "Drama" => "ドラマ",
        "Ecchi" => "お色気",
        "Fantasy" => "ファンタジー",
        "Horror" => "ホラー",
        "Mahou Shoujo" => "魔法少女",
        "Mecha" => "メカ",
        "Music" => "音楽",
        "Mystery" => "ミステリー",
        "Psychological" => "心理",
        "Romance" => "恋愛",
        "Sci-Fi" => "SF",
        "Slice of Life" => "日常",
        "Sports" => "スポーツ",
        "Supernatural" => "超常現象",
        "Thriller" => "スリラー",
        _ => name,
    }
}
