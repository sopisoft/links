use axum::http::{HeaderMap, header};

use crate::links::LinkId;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Lang {
    En,
    Ja,
}

impl Lang {
    pub const fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ja => "ja",
        }
    }
}

pub const LANGUAGE_COOKIE: &str = "sopi_lang";

pub fn preferred_language(headers: &HeaderMap) -> Option<Lang> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find_map(|(name, value)| {
            if name != LANGUAGE_COOKIE {
                return None;
            }
            match value {
                "ja" => Some(Lang::Ja),
                "en" => Some(Lang::En),
                _ => None,
            }
        })
}

pub const fn description(lang: Lang, id: LinkId) -> &'static str {
    match lang {
        Lang::En => description_en(id),
        Lang::Ja => description_ja(id),
    }
}

const fn description_en(id: LinkId) -> &'static str {
    match id {
        LinkId::Twitter => "I like and retweet.",
        LinkId::Misskey => "I enjoy reaction shooting.",
        LinkId::Mixi => "I participate in various communities.",
        LinkId::Annict => "I record the anime I watched.",
        LinkId::Github => "GitHub account.",
        LinkId::Discord => "Used mostly for viewing.",
        LinkId::Bluesky => "I do nothing there.",
    }
}

const fn description_ja(id: LinkId) -> &'static str {
    match id {
        LinkId::Twitter => "いいねやリツイートをしています",
        LinkId::Misskey => "リアクションシューティングをしています",
        LinkId::Mixi => "いろんなコミュニティに参加しています",
        LinkId::Annict => "視聴したアニメを記録しています",
        LinkId::Github => "GitHub のアカウントです",
        LinkId::Discord => "見るだけ",
        LinkId::Bluesky => "何もしていません",
    }
}

pub(super) fn detect_lang(headers: &HeaderMap) -> Lang {
    headers
        .get("accept-language")
        .and_then(|v| v.to_str().ok())
        .map(|raw| {
            raw.split(',')
                .fold((Lang::Ja, 0.0f32), |best, part| {
                    let mut p = part.trim().split(';');
                    let tag = p.next().unwrap_or("").trim();
                    let q = p
                        .find_map(|s| s.strip_prefix("q=").and_then(|s| s.parse::<f32>().ok()))
                        .unwrap_or(1.0);
                    let lang = lang_from_tag(tag);
                    match lang {
                        Some(l) if q > best.1 => (l, q),
                        _ => best,
                    }
                })
                .0
        })
        .unwrap_or(Lang::Ja)
}

fn lang_from_tag(tag: &str) -> Option<Lang> {
    if tag.len() < 2 {
        return None;
    }
    match tag.get(..2)?.to_ascii_lowercase().as_str() {
        "ja" => Some(Lang::Ja),
        "en" => Some(Lang::En),
        _ => None,
    }
}
