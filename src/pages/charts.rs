use maud::{Html, html};

pub type Series = Vec<(String, usize)>;

pub enum Kind {
    Doughnut,
    Trend,
    Histogram,
    Ranking,
}

pub fn chart(title: &str, series: &Series, kind: Kind, empty: &str) -> Html {
    let kind = match kind {
        Kind::Doughnut => "doughnut",
        Kind::Trend => "trend",
        Kind::Histogram => "histogram",
        Kind::Ranking => "ranking",
    };
    html! {
        section class="stats-chart" {
            h2 { (title) }
            @if series.is_empty() {
                p class="notice" { (empty) }
            } @else {
                div class="stats-chart-frame" {
                    canvas
                        data-chart=(kind)
                        data-series=(serde_json::json!(series).to_string())
                        role="img"
                        aria-label=(title) {}
                }
                ul class="visually-hidden" aria-label=(title) {
                    @for (label, count) in series {
                        li { (label) " " (count) }
                    }
                }
            }
        }
    }
}
