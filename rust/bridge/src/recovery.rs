const RECOVER_PAGE: &str = r###"<!doctype html>
<html lang="ru"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Новый пароль — Колонка</title>
<style>
body{margin:0;background:#efece6;color:#191714;font:16px/1.45 system-ui,sans-serif;
 display:flex;align-items:center;justify-content:center;min-height:100vh;padding:16px}
.card{background:#f7f5f0;border:1px solid #d8d3c9;border-radius:14px;padding:28px;max-width:420px;width:100%}
h1{font-size:20px;margin:0 0 8px}p{color:#57534b;margin:8px 0}
input{width:100%;box-sizing:border-box;padding:10px 12px;margin:10px 0;border:1px solid #d8d3c9;
 border-radius:8px;font:inherit;background:#fff;color:#191714}
button{width:100%;padding:11px;border:0;border-radius:8px;background:#191714;color:#efece6;font:inherit;cursor:pointer}
.err{color:#a03b3b}
</style></head><body><div class="card">
<h1>Новый пароль</h1>
__BODY__
</div></body></html>"###;

const RECOVER_OK: &str = r###"<p>Ссылка действительна. Задай новый пароль.</p>
<input id="p1" type="password" placeholder="Новый пароль">
<button onclick="reset()">Сохранить пароль</button>
<p id="msg" class="err"></p>
<script>
async function reset() {
  const r = await fetch(location.pathname, {method: "POST", headers: {"Content-Type": "application/json"},
    body: JSON.stringify({password: document.getElementById("p1").value})});
  const d = await r.json();
  document.getElementById("msg").textContent = r.ok ? "" : (d.detail || "Ошибка");
  if (r.ok) { document.getElementById("msg").textContent = ""; document.querySelector(".card").innerHTML =
    "<h1>Готово</h1><p>Пароль изменён. Входи по новому паролю.</p>"; }
}
</script>"###;

const RECOVER_BAD: &str =
    r###"<p class="err">Ссылка истекла или неверна. Запроси новую на странице входа.</p>"###;

use super::*;
use base64::engine::general_purpose::STANDARD;
use rusqlite::{OptionalExtension, params};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufStream},
    net::TcpStream,
};
async fn receive(stream: &mut BufStream<TcpStream>, expected: &str) -> Result<()> {
    for _ in 0..30 {
        let mut line = String::new();
        (&mut *stream).take(2048).read_line(&mut line).await?;
        ensure!(line.starts_with(expected), "mail relay refused request");
        if line.as_bytes().get(3) == Some(&b' ') {
            return Ok(());
        }
    }
    anyhow::bail!("invalid response")
}
async fn mail(to: &str, code: &str) -> Result<()> {
    ensure!(
        regex::Regex::new(r"^[a-zA-Z0-9_+.-]+@[a-zA-Z0-9.-]+$")?.is_match(to),
        "invalid recipient"
    );
    let mut stream = BufStream::new(TcpStream::connect("127.0.0.1:25").await?);
    receive(&mut stream, "220").await?;
    for (cmd, status) in [
        ("EHLO localhost".to_string(), "250"),
        ("MAIL FROM:<no-reply@ssh24.ru>".into(), "250"),
        (format!("RCPT TO:<{to}>"), "250"),
        ("DATA".into(), "354"),
    ] {
        stream.write_all(format!("{cmd}\r\n").as_bytes()).await?;
        stream.flush().await?;
        receive(&mut stream, status).await?;
    }
    let subject = STANDARD.encode("Восстановление пароля колонки");
    let body=STANDARD.encode(format!("Чтобы задать новый пароль, открой ссылку https://kolonka.ssh24.ru/assistant/recover/{code}\nСсылка действует один час."));
    let data = format!(
        "From: no-reply@ssh24.ru\r\nTo: {to}\r\nSubject: =?UTF-8?B?{subject}?=\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n"
    );
    stream.write_all(data.as_bytes()).await?;
    for part in body.as_bytes().chunks(76) {
        stream.write_all(part).await?;
        stream.write_all(b"\r\n").await?;
    }
    stream.write_all(b".\r\n").await?;
    stream.flush().await?;
    receive(&mut stream, "250").await
}
pub async fn handle(app: &App, method: &str, ip: String, code: &str, d: Value) -> Reply {
    let id = hex(&sha256(code.as_bytes()));
    if code == "send" && method == "POST" {
        panel::limit(app, &format!("recovery-{ip}"), now())?;
        let email = s(&d["email"]).trim().to_lowercase();
        let key = token(32)?;
        let hash = hex(&sha256(key.as_bytes()));
        let (to, digest) = (email.clone(), hash.clone());
        let exists=app.db.run(move|db|{
            db.execute("DELETE FROM recovery WHERE expires<?",[now()])?;
            Ok(db.execute("INSERT INTO recovery(token_hash,username,expires) SELECT ?,username,? FROM accounts WHERE email=? AND email<>'' LIMIT 1",params![digest,now()+3600.,to])?==1)
        }).await?;
        if exists
            && !matches!(
                tokio::time::timeout(Duration::from_secs(10), mail(&email, &key)).await,
                Ok(Ok(()))
            )
        {
            app.db
                .run(move |db| {
                    db.execute("DELETE FROM recovery WHERE token_hash=?", [hash])?;
                    Ok(())
                })
                .await?;
            return Err(reject(502, "Почтовый сервер не ответил"));
        }
        return Ok(response(json!({"ok":true})));
    }
    let reset = method == "POST";
    if !reset && method != "GET" {
        return Err(panel::invalid());
    }
    let bridge = app.clone();
    let ok = app
        .db
        .run(move |db| {
            let tx = db.transaction()?;
            let account = tx
                .query_row(
                    "SELECT username FROM recovery WHERE token_hash=? AND expires>?",
                    params![id, now()],
                    |r| r.get::<_, String>(0),
                )
                .optional()?;
            let Some(user) = account else {
                return Ok(false);
            };
            if reset {
                let owner = format!("acc:{user}");
                tx.execute(
                    "UPDATE accounts SET pass_hash=? WHERE username=?",
                    [&panel::password(&d)?, &user],
                )?;
                tx.execute("DELETE FROM recovery WHERE username=?", [user])?;
                panel::revoke(&tx, &owner, "")?;
                workspace::invalidate(&tx, &owner, false)?;
            }
            tx.commit()?;
            if reset {
                bridge.chats.invalidate(db);
            }
            Ok(true)
        })
        .await?;
    if !reset {
        let body = RECOVER_PAGE.replace("__BODY__", if ok { RECOVER_OK } else { RECOVER_BAD });
        let status = if ok {
            StatusCode::OK
        } else {
            StatusCode::BAD_REQUEST
        };
        return Ok((
            status,
            [("referrer-policy", "no-referrer")],
            axum::response::Html(body),
        )
            .into_response());
    }
    if !ok {
        return Err(reject(400, "Ссылка истекла или неверна"));
    }
    Ok(response(json!({"ok":true})))
}
