# DarkTorrent

A lightweight, open-source BitTorrent client powered by Rust and librqbit.

**Status:** early development; CLI engine prototype, not a desktop release.

## Run

Install stable Rust, then:

```sh
cargo run -- ./downloads 'magnet:?xt=urn:btih:...'
```

A local `.torrent` file may be supplied instead of a magnet. Downloads use the specified directory. Ctrl+C stops the session. Use only content you have permission to share.

## Architecture

Rust engine adapter first, then Tauri 2 + React/TypeScript desktop UI. No external server or telemetry. The engine is embedded in the process.

## Development

```sh
cargo fmt --all
cargo test --all-targets
cargo clippy --all-targets
```

See [roadmap](docs/roadmap.md). MIT license.
