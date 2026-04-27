use scraper::{Html, Selector};
use url::Url;

#[must_use]
pub fn extract_title(html: &str) -> Option<String> {
    let doc = Html::parse_document(html);
    let sel = Selector::parse("title").ok()?;
    doc.select(&sel).next().map(|el| el.text().collect::<String>().trim().to_owned()).filter(|t| !t.is_empty())
}

#[must_use]
pub fn extract_links(html: &str, base: &Url) ->  Vec<Url> {
    let doc = Html::parse_document(html);
    let Ok(sel) = Selector::parse("a[href]") else { return vec![]; };
    doc.select(&sel).filter_map(|el| el.value().attr("href")).filter_map(|href| {
        let mut u = base.join(href).ok()?;
        if !matches!(u.scheme(), "http" | "https") {
            return None;
        }
        u.set_fragment(None);
        Some(u)
    }).collect()
}