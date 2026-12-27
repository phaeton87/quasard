//! Local newline-delimited JSON endpoint for the persistent station CLI.
//! Only one writer owns the CLI. A text command and its payload are indivisible
//! and can never straddle a reconnect.
use serde::Deserialize;
use std::{io, process::Stdio, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    process::{ChildStdin, Command},
    sync::{Mutex, watch},
    time::{sleep, timeout},
};

const DEADLINE: Duration = Duration::from_secs(2);
const MAX_REQUEST: u64 = 65536;
type Session = Arc<Mutex<ChildStdin>>;
type Channel = watch::Receiver<Option<Session>>;

#[derive(Deserialize)]
struct Request {
    command: char,
    #[serde(default)]
    text: String,
}

fn parse(data: &[u8]) -> io::Result<Request> {
    let request: Request = serde_json::from_slice(data)?;
    match request.command {
        'o' | 'p' | 'n' | 'l' | 's' | 'c' => Ok(request),
        'q' if (1..=2000).contains(&request.text.chars().count())
            && !request.text.chars().any(|c| c < ' ') =>
        {
            Ok(request)
        }
        _ => Err(io::Error::other("invalid CLI command")),
    }
}

async fn send(mut input: impl AsyncWrite + Unpin, request: &Request) -> io::Result<()> {
    input.write_all(&[request.command as u8, b'\n']).await?;
    input.flush().await?;
    if request.command == 'q' {
        sleep(Duration::from_millis(80)).await;
        input.write_all(request.text.as_bytes()).await?;
        input.write_all(b"\n").await?;
        input.flush().await?;
    }
    Ok(())
}

async fn handle(socket: &mut TcpStream, mut ready: Channel) -> io::Result<()> {
    let mut data = Vec::new();
    let mut reader = BufReader::new(socket.take(MAX_REQUEST));
    timeout(DEADLINE, reader.read_until(b'\n', &mut data)).await??;
    if !data.ends_with(b"\n") {
        return Err(io::Error::other("incomplete request"));
    }
    let request = parse(&data)?;
    let session = timeout(DEADLINE, async {
        loop {
            if let Some(s) = ready.borrow_and_update().clone() {
                return Ok::<_, io::Error>(s);
            }
            ready.changed().await.map_err(io::Error::other)?;
        }
    })
    .await??;
    let mut stdin = timeout(DEADLINE, session.lock()).await?;
    if !ready
        .borrow()
        .as_ref()
        .is_some_and(|s| Arc::ptr_eq(s, &session))
    {
        return Err(io::Error::other("station reconnected"));
    }
    if let Err(err) = timeout(DEADLINE, send(&mut *stdin, &request))
        .await
        .map_err(io::Error::from)
        .and_then(|r| r)
    {
        // After a partial write the device may be waiting for a query.
        // Closing stdin prevents another command becoming part of that query.
        let _ = stdin.shutdown().await;
        return Err(err);
    }
    Ok(())
}

async fn connect(ready: &watch::Sender<Option<Session>>) -> io::Result<()> {
    let mut ssh=Command::new("ssh")
        .args(["-i","/opt/kolonka/station_ed25519","-p","2222",
            "-o","BatchMode=yes","-o","ConnectTimeout=5",
            "-o","ServerAliveInterval=10","-o","ServerAliveCountMax=2",
            "root@192.168.200.57",
            "export LD_LIBRARY_PATH=/system/vendor/quasar/libs; exec /system/vendor/quasar/q cli 2>&1"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).kill_on_drop(true).spawn()?;
    let input = Arc::new(Mutex::new(ssh.stdin.take().expect("piped input")));
    let mut output = BufReader::new(ssh.stdout.take().expect("piped output"));
    let mut line = Vec::new();
    loop {
        line.clear();
        if (&mut output)
            .take(MAX_REQUEST)
            .read_until(b'\n', &mut line)
            .await?
            == 0
        {
            break;
        }
        let message = String::from_utf8_lossy(&line);
        if message.contains("endpoint removed") {
            ready.send_replace(None);
        }
        if message.contains("endpoint added") {
            ready.send_replace(Some(input.clone()));
            eprintln!("CLI готов");
        }
    }
    ready.send_replace(None);
    drop(input);
    ssh.wait().await?;
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9087").await?;
    let (tx, rx) = watch::channel(None);
    tokio::spawn(async move {
        loop {
            if let Err(e) = connect(&tx).await {
                eprintln!("CLI connection: {e}")
            }
            tx.send_replace(None);
            sleep(Duration::from_secs(1)).await;
        }
    });
    loop {
        let (mut socket, _) = listener.accept().await?;
        let ready = rx.clone();
        tokio::spawn(async move {
            let response: &[u8] = match handle(&mut socket, ready).await {
                Ok(()) => b"{\"status\":\"ok\"}\n",
                Err(_) => b"{\"status\":\"error\"}\n",
            };
            let _ = socket.write_all(response).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_multiline_or_unknown_requests() {
        for item in [
            r#"{"command":"q","text":"one\nsecond"}"#,
            r#"{"command":"q"}"#,
            r#"{"command":"x"}"#,
            r#"{"command":"on"}"#,
        ] {
            assert!(parse(item.as_bytes()).is_err());
        }
        assert!(
            parse(format!(r#"{{"command":"q","text":"{}"}}"#, "я".repeat(2001)).as_bytes())
                .is_err()
        );
    }
    #[tokio::test]
    async fn writes_the_two_cli_lines() {
        let mut out = Vec::new();
        send(
            &mut out,
            &parse(r#"{"command":"q","text":"тест"}"#.as_bytes()).unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(out, "q\nтест\n".as_bytes());
        out.clear();
        send(&mut out, &parse(br#"{"command":"p"}"#).unwrap())
            .await
            .unwrap();
        assert_eq!(out, b"p\n");
    }
}
