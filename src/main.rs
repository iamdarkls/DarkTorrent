mod engine;

use anyhow::{Context, Result};
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let output = PathBuf::from(args.next().context("Usage: darktorrent <output directory> <magnet or torrent file>")?);
    let input = args.next().context("Missing magnet or torrent file")?;
    anyhow::ensure!(args.next().is_none(), "Too many arguments");
    let source = engine::Source::parse(input);
    let session = engine::Engine::new(output).await?;
    let result = tokio::select! {
        result = session.download(source) => result,
        signal = tokio::signal::ctrl_c() => {
            signal.context("Failed to listen for Ctrl+C")
        }
    };
    session.stop().await;
    result
}
