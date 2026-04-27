mod crawler;
mod fetcher;
mod parser;

use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{EnvFilter, fmt};
use url::Url;
use fetcher::HttpFetcher;

#[derive(Parser, Debug)]
#[command(name = "scraper")]
struct Cli {
    #[arg(required = true)]
    urls: Vec<String>,

    #[arg(short, long, default_value_t = 2)]
    depth: usize,

    #[arg(short, long, default_value_t = 8)]
    concurrency: usize,

    #[arg(long)]
    domain: Option<String>,

    #[arg(short, long, default_value_t = 10)]
    timeout: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    fmt().with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"))).compact().init();
    let cli = Cli::parse();

    let seeds: Vec<Url> = cli.urls.iter().filter_map(|raw| {
        Url::parse(raw).inspect_err(|e|tracing::warn!(url = raw.as_str(), error = %e, "bad url")).ok()
    }).collect();

    if seeds.is_empty() {
        anyhow::bail!("no valid urls");
    }

    tracing::info!(seeds = seeds.len(), dept = cli.depth, concurrency = cli.concurrency, "starting crawl");

    let fetcher = Arc::new(HttpFetcher::new(cli.timeout)?);
    let results = crawler::crawl(fetcher, seeds, cli.depth, cli.concurrency, cli.domain).await;

    println!();
    for r in &results {
        println!("[d={} {} {:>7}B] {} -- {}", r.depth, r.status, r.content_length, r.url, r.title.as_deref().unwrap_or("-"));
    }
    println!("\n{} pages", results.len());

    Ok(())
}