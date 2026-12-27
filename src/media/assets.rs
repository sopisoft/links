pub const ICON_SIZE: u32 = 128;
pub const OGP_WIDTH: u32 = 1200;
pub const OGP_HEIGHT: u32 = 630;

const WORDMARK: &str = r##"
<path fill="#f5f5f5" d="M77 47H64c-1-5-5-8-11-8s-10 3-10 7c0 4 4 5 12 7 14 3 24 7 24 21 0 13-11 21-26 21-16 0-27-8-29-22h14c1 6 6 9 15 9 7 0 11-2 11-7 0-4-4-6-14-8-13-3-22-7-22-20 0-12 10-20 25-20 14 0 23 7 24 20Z"/>
<circle fill="#f5f5f5" cx="96" cy="86" r="9"/>
"##;

pub fn icon_svg() -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" role="img" aria-label="sopi.dev"><rect width="128" height="128" rx="32" fill="#171717"/>{WORDMARK}</svg>"##
    )
}

pub fn ogp_svg() -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 630" role="img" aria-label="sopi.dev"><rect width="1200" height="630" rx="48" fill="#171717"/><g transform="translate(408 123) scale(3)">{WORDMARK}</g></svg>"##
    )
}
