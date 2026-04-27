# web_scraper

A multithreaded web crawler written in rust because why not

built this to learn rust

## build

```bash
cargo build --release
```

## run

```bash
cargo run -- https://www.rust-lang.org/ --depth 2 --domain www.rust-lang.org
```

## what it does

bfs crawl starting from seed urls. extracts titles, follows links, respects depth and domain constraints. uses tokio for async, reqwest for http, scraper for html.

## flags

- `-d` depth (default: 2)
- `-c` concurrency (default: 8)
- `--domain` restrict to domain
- `--timeout` http timeout in seconds (default: 10)

## dependencies
tokio, reqwest, scraper, clap
