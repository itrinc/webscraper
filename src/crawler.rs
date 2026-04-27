#![allow(clippy::module_name_repetitions)]

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use anyhow::Result;
use tokio::{sync::Semaphore, task::JoinSet};
use tracing::{info, instrument, warn};
use url::Url;
use crate::fetcher::Fetcher;
use crate::parser::{extract_title, extract_links};

// not crawling these
const SKIP_EXT: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "svg", "webp", "ico", "pdf", "zip", "tar", "gz", "mp4", "mp3", "avi", "mov", "woff", "woff2", "ttf", "eot",
];

#[derive(Debug, Clone)]
pub struct CrawlResult {
    pub url: String,
    pub status: u16,
    pub title: Option<String>,
    pub content_length: usize,
    pub depth: usize,
}

// bfs, one level at a time\
#[instrument(skip_all)]
pub async fn crawl(fetcher: Arc<dyn Fetcher>, seeds: Vec<Url>, max_depth: usize, concurrency: usize, domain: Option<String>) -> Vec<CrawlResult> {
    let sem = Arc::new(Semaphore::new(concurrency));
    let mut seen: HashSet<Url> = HashSet::new();
    let mut q: VecDeque<(Url, usize)> = seeds.into_iter().filter(|u| seen.insert(u.clone())).map(|u| (u, 0)).collect();
    let mut out = Vec::new();

    while !q.is_empty() {
        let mut tasks = JoinSet::new();
        for (url, depth) in std::mem::take(&mut q) {
            let f = Arc::clone(&fetcher);
            let s = Arc::clone(&sem);
            tasks.spawn(async move {
            let _permit = s.acquire().await.ok()?;
            fetch_one(f, url, depth).await.ok()});
        }
        while let Some(j) = tasks.join_next().await {
            let Some((res, links)) = j.ok().flatten() else {
                continue;
            };
            info!(url = %res.url, d = res.depth, bytes = res.content_length, "ok");
            let nd = res.depth + 1;
            out.push(res);
            if nd > max_depth {
                continue;
            }
            for link in links {
                if ok_to_follow(&link, domain.as_deref()) && seen.insert(link.clone()) {
                    q.push_back((link, nd));
                }
            }
        }
    }
    out    
}

fn ok_to_follow(url: &Url, domain: Option<&str>) -> bool {
    if let Some(d) = domain && url.host_str() != Some(d) { return false; }
    let ext = std::path::Path::new(url.path()).extension().and_then(std::ffi::OsStr::to_str).unwrap_or("");
    !SKIP_EXT.contains(&ext)
}

#[instrument(skip_all, fields(url = %url, depth))]
async fn fetch_one(fetcher: Arc<dyn Fetcher>, url: Url, depth: usize) -> Result< (CrawlResult, Vec<Url>)> {
    let s = url.to_string();
    match fetcher.fetch(&s).await {
        Ok(r) => Ok((
            CrawlResult {
                url: s,
                status: r.status,
                title: extract_title(&r.html),
                content_length: r.html.len(),
                depth,
            },
            extract_links(&r.html, &url),
        )),
        Err(e) => {
            warn!(error = %e, "fetch failed");
            Err(e)
        }
    }
}