use maud::{Html, html};

use super::{copy, i18n::Lang};

pub(super) fn render(lang: Lang, preferred_lang: Option<Lang>) -> Html {
    html! {
        section class="detail" {
            a class="back" href="/" data-replace-navigation {
                span aria-hidden="true" { "←" }
                (copy(lang, "All links", "リンク一覧"))
            }
            h1 { (copy(lang, "Settings", "設定")) }
            fieldset class="theme-choices" {
                legend { (copy(lang, "Appearance", "外観")) }
                label {
                    input type="radio" name="theme" value="system" checked;
                    (copy(lang, "System", "システム"))
                }
                label {
                    input type="radio" name="theme" value="light";
                    (copy(lang, "Light", "ライト"))
                }
                label {
                    input type="radio" name="theme" value="dark";
                    (copy(lang, "Dark", "ダーク"))
                }
            }
            form method="post" action="/settings/language" data-replace-language {
                fieldset class="theme-choices language-choices" {
                    legend { (copy(lang, "Language", "言語")) }
                    div class="language-options" {
                        button
                            type="submit"
                            name="language"
                            value="system"
                            aria-pressed=(preferred_lang.is_none())
                        { (copy(lang, "System", "システム")) }
                        button
                            type="submit"
                            name="language"
                            value="ja"
                            aria-pressed=(preferred_lang == Some(Lang::Ja))
                        {
                            span lang="ja" { "日本語" }
                        }
                        button
                            type="submit"
                            name="language"
                            value="en"
                            aria-pressed=(preferred_lang == Some(Lang::En))
                        {
                            span lang="en" { "English" }
                        }
                    }
                }
            }
        }
    }
}
