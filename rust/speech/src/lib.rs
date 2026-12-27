//! Private transport between the station and its preloaded local recognizer.
//! A request is a little-endian length in bytes followed by mono f32 LE at 16 kHz.
//! Replies use the same framing with UTF-8 instead of samples. Zero probes readiness.
use std::{
    io::{self, Error, ErrorKind, Read, Result, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    path::Path,
    process::{Child, Command, Stdio},
    time::Duration,
};

pub const MAX_SAMPLES: usize = 24 * 16000;
const MAX_TEXT: usize = 64 * 1024;
const READY: &str = "GigaAM v3_e2e_rnnt ready";

fn receive(input: &mut impl Read, limit: usize) -> Result<Option<Vec<u8>>> {
    let mut length = [0u8; 4];
    loop {
        match input.read(&mut length[..1]) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    input.read_exact(&mut length[1..])?;
    let n = u32::from_le_bytes(length) as usize;
    if n > limit {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut data = vec![0; n];
    input.read_exact(&mut data)?;
    Ok(Some(data))
}

fn send(out: &mut impl Write, data: &[u8]) -> Result<()> {
    out.write_all(&(data.len() as u32).to_le_bytes())?;
    out.write_all(data)?;
    out.flush()
}

pub fn serve(
    mut input: impl Read,
    mut output: impl Write,
    mut recognize: impl FnMut(&[f32]) -> Result<String>,
) -> Result<()> {
    while let Some(request) = receive(&mut input, MAX_SAMPLES * 4)? {
        if request.is_empty() {
            send(&mut output, READY.as_bytes())?;
            continue;
        }
        let (samples, partial) = request.as_chunks::<4>();
        if !partial.is_empty() || samples.len() < 512 {
            return Err(ErrorKind::InvalidData.into());
        }
        let pcm = samples
            .iter()
            .map(|s| f32::from_le_bytes(*s))
            .collect::<Vec<_>>();
        let text = recognize(&pcm)?;
        if text.len() > MAX_TEXT {
            return Err(ErrorKind::InvalidData.into());
        }
        send(&mut output, text.as_bytes())?;
    }
    Ok(())
}

pub struct Worker {
    child: Child,
    socket: UnixStream,
}
impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Worker {
    pub fn start(binary: &Path, libraries: &Path, models: &Path) -> Result<Self> {
        let (socket, peer) = UnixStream::pair()?;
        socket.set_read_timeout(Some(Duration::from_secs(90)))?;
        socket.set_write_timeout(Some(Duration::from_secs(15)))?;
        let child = Command::new(binary)
            .args(["--serve"])
            .arg(models)
            .env_clear()
            .env("LD_LIBRARY_PATH", libraries)
            .env("OMP_NUM_THREADS", "1")
            .env("MKL_NUM_THREADS", "1")
            .stdin(Stdio::from(OwnedFd::from(peer.try_clone()?)))
            .stdout(Stdio::from(OwnedFd::from(peer)))
            .spawn()?;
        let mut worker = Self { child, socket };
        if worker.request(&[])? != READY {
            return Err(ErrorKind::InvalidData.into());
        }
        worker
            .socket
            .set_read_timeout(Some(Duration::from_secs(30)))?;
        Ok(worker)
    }

    fn request(&mut self, data: &[u8]) -> Result<String> {
        send(&mut self.socket, data)?;
        let bytes = receive(&mut self.socket, MAX_TEXT)?.ok_or(ErrorKind::UnexpectedEof)?;
        String::from_utf8(bytes).map_err(|_| ErrorKind::InvalidData.into())
    }

    /// An interrupted inference has no side effects. Only re-send PCM once on
    /// a broken transport. No commands or text are executed by the worker.
    pub fn exchange(
        slot: &mut Option<Self>,
        pcm: Option<&[u8]>,
        mut launch: impl FnMut() -> Result<Self>,
    ) -> Result<String> {
        let mut retry = true;
        loop {
            let worker = match slot {
                Some(worker) => worker,
                None => slot.insert(launch()?),
            };
            let Some(data) = pcm else {
                return Ok(String::new());
            };
            let error = match worker.transcribe(data) {
                Ok(text) => return Ok(text),
                Err(error) if error.kind() == ErrorKind::InvalidInput => return Err(error),
                Err(error) => error,
            };
            // Retire the entire stream even on timeouts. A delayed reply
            // must never be mistaken for the next utterance.
            *slot = None;
            if !retry
                || !matches!(
                    error.kind(),
                    ErrorKind::BrokenPipe
                        | ErrorKind::UnexpectedEof
                        | ErrorKind::ConnectionReset
                        | ErrorKind::NotConnected
                        | ErrorKind::ConnectionAborted
                )
            {
                return Err(error);
            }
            retry = false;
        }
    }

    pub fn transcribe(&mut self, pcm: &[u8]) -> Result<String> {
        if !pcm.len().is_multiple_of(4) || !(512 * 4..=MAX_SAMPLES * 4).contains(&pcm.len()) {
            return Err(Error::new(
                io::ErrorKind::InvalidInput,
                "invalid audio size",
            ));
        }
        self.request(pcm)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relaunch_is_bounded() {
        let mut count = 0;
        let mut slot = None;
        let outcome = Worker::exchange(&mut slot, Some(&[0; 2048]), || {
            count += 1;
            let (socket, peer) = UnixStream::pair()?;
            drop(peer);
            let child = Command::new("/bin/true").spawn()?;
            Ok(Worker { socket, child })
        });
        assert!(outcome.is_err() && slot.is_none());
        assert_eq!(count, 2);
    }

    #[test]
    fn successive_frames() {
        let mut requests = vec![];
        send(&mut requests, &[]).unwrap();
        send(&mut requests, &0.25_f32.to_le_bytes().repeat(512)).unwrap();
        send(&mut requests, &[0; 4096]).unwrap();
        let mut replies = vec![];
        serve(&requests[..], &mut replies, |pcm| {
            Ok(if pcm[0] == 0.25 { "голос" } else { "" }.into())
        })
        .unwrap();
        let mut cursor = &replies[..];
        for expected in [READY, "голос", ""] {
            assert_eq!(
                receive(&mut cursor, MAX_TEXT).unwrap().unwrap(),
                expected.as_bytes()
            );
        }
        assert!(receive(&mut cursor, MAX_TEXT).unwrap().is_none());
    }
    #[test]
    fn malformed() {
        for bad in [
            &[255; 4][..],
            &[1; 2],
            &[1, 0, 0, 0, 2],
            &[4, 0, 0, 0, 1, 2, 3, 4],
            &[0, 8, 0, 0],
        ] {
            assert!(serve(bad, io::sink(), |_| panic!()).is_err());
        }
    }
}
