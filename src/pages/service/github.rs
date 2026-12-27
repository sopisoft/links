use maud::{Html, html};

use crate::{
    pages::{copy, i18n::Lang},
    services::github::Repositories,
};

pub(super) fn render(result: Option<Repositories>, lang: Lang) -> Html {
    let stale = copy(
        lang,
        "Showing saved data.",
        "保存済みの情報を表示しています。",
    );
    let empty = copy(
        lang,
        "No public repositories.",
        "公開リポジトリはありません。",
    );
    let unavailable = copy(
        lang,
        "GitHub data is temporarily unavailable.",
        "GitHubのデータを一時的に取得できません。",
    );
    html! {
        section class="repositories" {
            h2 { (copy(lang, "Repositories", "リポジトリ")) }
            @if let Some(result) = result {
                @if result.stale {
                    p class="notice" { (stale) }
                }
                @if result.entries.is_empty() {
                    p class="notice" { (empty) }
                } @else {
                    ul class="repository-grid" {
                        @for repo in {
                            result
                                .entries
                                .iter()
                                .filter(|repo| repo.url.starts_with("https://github.com/"))
                        } {
                            li {
                                a   class="repository-card"
                                    href=(&repo.url)
                                    target="_blank"
                                    rel="noreferrer"
                                {
                                    strong { (&repo.name) }
                                    span class="repository-arrow" aria-hidden="true" { "↗" }
                                    p {
                                        @if let Some(summary) = &repo.description { (summary) }
                                    }
                                    small {
                                        (repo.language.as_deref().unwrap_or("—"))
                                        " · ★ "
                                        (repo.stars)
                                    }
                                }
                            }
                        }
                    }
                }
            } @else {
                p class="notice" { (unavailable) }
                a href="/github" { (copy(lang, "Try again", "再試行")) }
            }
        }
    }
}
