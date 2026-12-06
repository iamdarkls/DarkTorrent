use anyhow::{Context, Result};
use librqbit::{AddTorrent, Session};
use std::{ffi::OsString, path::PathBuf, sync::Arc};

#[derive(Debug, PartialEq, Eq)]
pub enum Source {
    Magnet(String),
    File(PathBuf),
}

impl Source {
    pub fn parse(input: OsString) -> Self {
        match input.to_str() {
            Some(value) if value.starts_with("magnet:?") => Self::Magnet(value.to_owned()),
            _ => Self::File(PathBuf::from(input)),
        }
    }
}

pub struct Engine {
    session: Arc<Session>,
}

impl Engine {
    pub async fn new(output: PathBuf) -> Result<Self> {
        tokio::fs::create_dir_all(&output).await?;
        let session = Session::new(output).await.context("Cannot initialize torrent session")?;
        Ok(Self { session })
    }

    pub async fn download(&self, source: Source) -> Result<()> {
        let response = match source {
            Source::Magnet(link) => self.session.add_torrent(AddTorrent::from_url(&link), None).await?,
            Source::File(path) => {
                let bytes = tokio::fs::read(path).await.context("Cannot read torrent file")?;
                self.session.add_torrent(AddTorrent::from_bytes(bytes), None).await?
            }
        };
        let handle = response.into_handle().context("Torrent has no managed handle")?;
        println!("Torrent added. Press Ctrl+C to stop.");
        handle.wait_until_completed().await?;
        println!("Download complete.");
        Ok(())
    }

    pub async fn stop(&self) {
        self.session.stop().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_magnet_and_file() {
        assert_eq!(Source::parse("magnet:?xt=urn:btih:test".into()), Source::Magnet("magnet:?xt=urn:btih:test".into()));
        assert_eq!(Source::parse("test.torrent".into()), Source::File("test.torrent".into()));
    }
}
