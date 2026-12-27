use super::{Error, Proxy, upstream};
use axum::http::StatusCode;
use std::{
    io,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, SystemTime},
};
use tempfile::{Builder, TempPath};
use tokio::{
    fs::{self, File},
    io::AsyncWriteExt,
    sync::Mutex as AsyncMutex,
    time::timeout,
};

const LIMIT: u64 = 512 * 1024 * 1024;

pub struct Cache {
    dir: PathBuf,
    // A bounded number of locks even when a client requests many different IDs.
    slots: [AsyncMutex<()>; 128],
    eviction: std::sync::Arc<Mutex<()>>,
}

impl Cache {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            slots: std::array::from_fn(|_| AsyncMutex::new(())),
            eviction: Default::default(),
        }
    }

    pub async fn open(&self, proxy: &Proxy, id: i64, bitrate: i64) -> Result<File, Error> {
        let key = format!("{id}-{bitrate}");
        let slot = (id as usize ^ bitrate as usize) % self.slots.len();
        let _lock = self.slots[slot].lock().await;
        let path = self.dir.join(format!("{key}.mp3"));
        let mut downloaded = None;
        loop {
            let gate = self.eviction.clone();
            let dest = path.clone();
            let new_file: Option<TempPath> = downloaded.take();
            // Open before releasing the eviction lock. An in-flight reader retains
            // its descriptor even if another cache insertion unlinks its file.
            let hit = tokio::task::spawn_blocking(move || -> io::Result<_> {
                let _guard = gate.lock().map_err(|_| io::Error::other("cache lock"))?;
                if let Some(tmp) = new_file {
                    tmp.persist(&dest).map_err(|e| e.error)?;
                    trim(&dest, LIMIT)?;
                }
                match std::fs::File::open(&dest) {
                    Ok(f) if f.metadata()?.len() > 0 => {
                        // Keep Last-Modified and If-Range stable on cache hits.
                        f.set_times(std::fs::FileTimes::new().set_accessed(SystemTime::now()))?;
                        Ok(Some(f))
                    }
                    Ok(_) => Ok(None),
                    Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
                    Err(e) => Err(e),
                }
            })
            .await
            .map_err(io::Error::other)??;
            if let Some(f) = hit {
                return Ok(File::from_std(f));
            }
            fs::create_dir_all(&self.dir).await?;
            downloaded = Some(self.download(proxy, id, bitrate).await?);
        }
    }

    async fn download(&self, proxy: &Proxy, id: i64, bitrate: i64) -> Result<TempPath, Error> {
        let jwt = proxy.jwt().await?;
        let token = proxy.media_token(&jwt).await?;
        let mut url = proxy.url(&["api", "tracks", &id.to_string(), "transcode"]);
        url.query_pairs_mut()
            .append_pair("format", "mp3")
            .append_pair("bitrate", &bitrate.to_string())
            .append_pair("token", &token);
        let wait = Duration::from_secs(30);
        let timed_out = |_| Error(StatusCode::BAD_GATEWAY, "upstream error: timeout");
        let mut response = upstream(
            timeout(wait, proxy.client.get(url).bearer_auth(jwt).send())
                .await
                .map_err(timed_out)??,
        )?;
        let too_large = || {
            Error(
                StatusCode::BAD_GATEWAY,
                "upstream track exceeds cache limit",
            )
        };
        if response.content_length().is_some_and(|n| n > LIMIT) {
            return Err(too_large());
        }
        let (file, tmp) = Builder::new()
            .suffix(".part")
            .tempfile_in(&self.dir)?
            .into_parts();
        let mut target = File::from_std(file);
        let mut written = 0;
        while let Some(chunk) = timeout(wait, response.chunk()).await.map_err(timed_out)?? {
            written += chunk.len() as u64;
            if written > LIMIT {
                return Err(too_large());
            }
            target.write_all(&chunk).await?;
        }
        if written == 0 {
            return Err(Error(StatusCode::BAD_GATEWAY, "empty upstream track"));
        }
        target.flush().await?;
        Ok(tmp)
    }
}

fn trim(keep: &std::path::Path, limit: u64) -> io::Result<()> {
    let mut files = Vec::new();
    let mut total = 0;
    for item in std::fs::read_dir(keep.parent().unwrap())? {
        let item = item?;
        let p = item.path();
        if p.extension().is_none_or(|ext| ext != "mp3") || !item.file_type()?.is_file() {
            continue;
        }
        let meta = item.metadata()?;
        total += meta.len();
        if p != keep {
            files.push((meta.accessed()?, p, meta.len()));
        }
    }
    files.sort_unstable();
    for (_, p, size) in files {
        if total <= limit {
            break;
        }
        std::fs::remove_file(p)?;
        total -= size;
    }
    Ok(())
}

#[test]
fn eviction_keeps_new_track_and_open_reader() {
    let dir = tempfile::tempdir().unwrap();
    let a = dir.path().join("a.mp3");
    let b = dir.path().join("b.mp3");
    std::fs::write(&a, b"track1").unwrap();
    let opened = std::fs::File::open(&a).unwrap();
    std::fs::write(&b, b"track2").unwrap();
    trim(&b, 6).unwrap();
    assert!(!a.exists() && b.exists());
    assert_eq!(std::io::read_to_string(opened).unwrap(), "track1");
}
