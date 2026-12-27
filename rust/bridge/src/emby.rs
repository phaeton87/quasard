//! TV playback must stay on the configured screen and profile.
use super::*;
#[path = "tracks.rs"]
mod tracks;
use devices::{account, component, emby};
const GET: reqwest::Method = reqwest::Method::GET;
const POST: reqwest::Method = reqwest::Method::POST;
use tokio::{sync::Mutex as AsyncMutex, time::sleep};
static LOCK: AsyncMutex<()> = AsyncMutex::const_new(());
fn value(v: &Value) -> String {
    v.as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| v.to_string())
}
fn screen(data: &Value, config: &Value) -> Result<Option<Value>> {
    let id = value(&config["device_internal_id"]);
    let ip = s(&config["tv_ip"]);
    ensure!(
        !ip.is_empty() && !config["device_internal_id"].is_null(),
        "screen not configured"
    );
    let found: Vec<_> = data
        .as_array()
        .context("missing screens")?
        .iter()
        .filter(|v| {
            value(&v["InternalDeviceId"]) == id
                && s(&v["RemoteEndPoint"]).split(':').next() == Some(ip)
        })
        .collect();
    ensure!(found.len() <= 1, "ambiguous screen");
    if let Some(session) = found.first() {
        ensure!(
            session["UserId"] == config["user_id"] && !s(&session["UserId"]).is_empty(),
            "wrong player profile"
        );
        ensure!(
            session["SupportsRemoteControl"] == true,
            "control unavailable"
        );
        return Ok(Some((*session).clone()));
    }
    Ok(None)
}
pub async fn active(app: &Bridge) -> Result<Value> {
    let (_, cfg) = account("emby").await?;
    session(app, &cfg).await
}
async fn session(app: &Bridge, cfg: &Value) -> Result<Value> {
    let all = emby(app, GET, "/Sessions", &[], None).await?;
    screen(&all, cfg)?.context("no active screen")
}
async fn control(app: &Bridge, cfg: &Value, name: &str, secs: Option<f64>) -> Result<String> {
    let before = session(app, cfg).await?;
    let item = &before["NowPlayingItem"];
    let id = component(s(&before["Id"]))?;
    let media = component(s(&item["Id"]))?;
    let ticks = int(&before["PlayState"]["PositionTicks"]);
    let paused = before["PlayState"]["IsPaused"] == true;
    if name == "what" {
        return Ok(format!(
            "Сейчас на телевизоре {} {}.",
            s(&item["SeriesName"]),
            s(&item["Name"])
        ));
    }
    if name == "remaining" {
        let duration = int(&item["RunTimeTicks"]);
        ensure!(duration > ticks, "unknown duration");
        return Ok(format!(
            "До конца около {} мин.",
            (duration - ticks) / 600_000_000
        ));
    }
    if name == "Pause" && paused || name == "Unpause" && !paused {
        return Ok("Уже так.".into());
    }
    let route = format!("/Sessions/{id}/Playing/{name}");
    let mut body = json!({"Command":name});
    let position = ticks
        .saturating_add((secs.unwrap_or_default() * 1e7) as i64)
        .max(0);
    if name == "Seek" {
        ensure!(position < int(&item["RunTimeTicks"]), "out of range");
        body["SeekPositionTicks"] = json!(position);
    }
    emby(app, POST, &route, &[], Some(&body)).await?;
    for _ in 0..10 {
        sleep(Duration::from_millis(350)).await;
        let after = session(app, cfg).await?;
        ensure!(after["Id"] == id, "session changed");
        let current = s(&after["NowPlayingItem"]["Id"]);
        let confirmed = match name {
            "Pause" | "Unpause" => {
                current == media && after["PlayState"]["IsPaused"] == (name == "Pause")
            }
            "Stop" => current.is_empty(),
            "NextTrack" | "PreviousTrack" => !current.is_empty() && current != media,
            "Seek" => {
                current == media
                    && int(&after["PlayState"]["PositionTicks"]).abs_diff(position)
                        <= 5 * 10_000_000
            }
            _ => false,
        };
        if confirmed {
            return Ok("Готово.".into());
        }
    }
    anyhow::bail!("no playback confirmation")
}
#[derive(Default, Debug, PartialEq)]
struct Title<'a> {
    name: &'a str,
    year: Option<i64>,
    season: Option<i64>,
    episode: Option<i64>,
    rewind: bool,
}
fn selection(mut name: &str, series: bool) -> Title<'_> {
    use regex::Regex;
    use std::sync::LazyLock;
    static YEAR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(.+?)\s+\(?((?:19|20)\d{2})\)?(?: года)?$").unwrap());
    static EP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(.+?)\s+(?:сезон (\d+)|(\d+) сезон)(?:[ ,]+(?:сери[яю] (\d+)|(\d+) сери[яю]))?$",
        )
        .unwrap()
    });
    let mut result = Title::default();
    if let Some(title) = name
        .strip_suffix(" сначала")
        .or_else(|| name.strip_suffix(" с самого начала"))
    {
        result.rewind = true;
        name = title;
    }
    if series && let Some(c) = EP.captures(name) {
        name = c.get(1).unwrap().as_str().trim_end_matches(',');
        result.season = c
            .get(2)
            .or_else(|| c.get(3))
            .and_then(|v| v.as_str().parse().ok());
        result.episode = c
            .get(4)
            .or_else(|| c.get(5))
            .and_then(|v| v.as_str().parse().ok());
    }
    if let Some(c) = YEAR.captures(name) {
        name = c.get(1).unwrap().as_str();
        result.year = c[2].parse().ok();
    }
    result.name = name.trim();
    result
}
#[test]
fn episode_and_year() {
    assert_eq!(
        selection("сериал 2023 года сезон 2 серия 4 сначала", true),
        Title {
            name: "сериал",
            year: Some(2023),
            season: Some(2),
            episode: Some(4),
            rewind: true
        }
    );
    assert_eq!(selection("1984", false).name, "1984");
    assert_eq!(selection("дюна (2021)", false).year, Some(2021));
}
async fn start(app: &Bridge, home: &str, cfg: &Value, query: &str, kind: &str) -> Result<String> {
    let title_request = selection(query, kind == "Series");
    let query = title_request.name;
    ensure!(!query.is_empty(), "empty title");
    let uid = component(s(&cfg["user_id"]))?;
    let result = emby(
        app,
        GET,
        &format!("/Users/{uid}/Items"),
        &[
            ("SearchTerm", query),
            ("Recursive", "true"),
            ("IncludeItemTypes", kind),
            ("Fields", "UserData,OriginalTitle,ProductionYear"),
            ("Limit", "100"),
        ],
        None,
    )
    .await?;
    let items = result["Items"].as_array().context("missing results")?;
    let normalized = local::normal(query);
    let candidates: Vec<_> = items
        .iter()
        .filter(|item| {
            title_request
                .year
                .is_none_or(|year| item["ProductionYear"] == year)
                && ["Name", "OriginalTitle"]
                    .iter()
                    .any(|key| local::normal(s(&item[*key])) == normalized)
        })
        .collect();
    if candidates.is_empty() {
        return Ok("Не нашла точного совпадения в Emby.".into());
    }
    if candidates.len() > 1 {
        return Ok("Нашла несколько вариантов. Уточни название и год.".into());
    }
    let choice = candidates[0];
    let title = s(&choice["Name"]);
    let mut queue = vec![choice.clone()];
    if choice["Type"] == "Series" {
        let id = component(s(&choice["Id"]))?;
        let episodes = emby(
            app,
            GET,
            &format!("/Shows/{id}/Episodes"),
            &[
                ("UserId", uid),
                ("IsMissing", "false"),
                ("Fields", "UserData"),
            ],
            None,
        )
        .await?;
        let mut available: Vec<_> = episodes["Items"]
            .as_array()
            .context("missing episodes")?
            .iter()
            .filter(|v| {
                int(&v["ParentIndexNumber"]) > 0
                    && v["IsMissing"] != true
                    && !s(&v["Id"]).is_empty()
            })
            .collect();
        available.sort_by_key(|v| (int(&v["ParentIndexNumber"]), int(&v["IndexNumber"])));
        let first = available.iter().position(|v| {
            if let Some(season) = title_request.season {
                v["ParentIndexNumber"] == season
                    && title_request.episode.is_none_or(|n| v["IndexNumber"] == n)
            } else {
                title_request.rewind || v["UserData"]["Played"] != true
            }
        });
        if first.is_none() && title_request.season.is_some() {
            return Ok("Не нашла такой серии в Emby.".into());
        }
        queue = available
            .iter()
            .skip(first.unwrap_or(available.len()))
            .take(60)
            .map(|v| (*v).clone())
            .collect();
        if queue.is_empty() {
            return Ok("В этом сериале не осталось непросмотренных серий.".into());
        }
    }
    let ids: Vec<_> = queue
        .iter()
        .map(|v| component(s(&v["Id"])))
        .collect::<Result<_>>()?;
    let offset = if title_request.rewind {
        0
    } else {
        int(&queue[0]["UserData"]["PlaybackPositionTicks"]).max(0)
    };
    let sessions = emby(app, GET, "/Sessions", &[], None).await?;
    let mut target = screen(&sessions, cfg)?;
    if target.is_none() {
        devices::execute(app, home, "tv_on", &Value::Null).await?;
        for _ in 0..12 {
            sleep(Duration::from_millis(700)).await;
            if let Ok(v) = session(app, cfg).await {
                target = Some(v);
                break;
            }
        }
    }
    let target = target.context("no Emby session")?;
    let sid = component(s(&target["Id"]))?;
    if target["NowPlayingItem"]["Id"] == ids[0] {
        if title_request.rewind {
            let current = int(&target["PlayState"]["PositionTicks"]);
            control(app, cfg, "Seek", Some(-(current as f64) / 1e7)).await?;
        }
        if target["PlayState"]["IsPaused"] == true {
            return control(app, cfg, "Unpause", None).await;
        }
        return Ok(format!("На телевизоре идёт «{title}»."));
    }
    let request = json!({"ItemIds":ids,"PlayCommand":"PlayNow","StartPositionTicks":offset});
    emby(
        app,
        POST,
        &format!("/Sessions/{sid}/Playing"),
        &[],
        Some(&request),
    )
    .await?;
    for _ in 0..12 {
        sleep(Duration::from_millis(500)).await;
        let active = session(app, cfg).await?;
        if active["Id"] == sid
            && active["NowPlayingItem"]["Id"] == ids[0]
            && active["PlayState"]["IsPaused"] == false
        {
            return Ok(format!("На телевизоре идёт «{title}»."));
        }
    }
    anyhow::bail!("unconfirmed playback")
}
pub async fn route(app: &Bridge, home: &str, t: &str) -> Option<String> {
    if let Some(choice) = tracks::parse(t) {
        let _lock = LOCK.lock().await;
        let result = async {
            let (_, cfg) = account("emby").await?;
            tracks::execute(app, &cfg, choice).await
        }
        .await;
        return Some(result.unwrap_or_else(|_| "Emby не подтвердил выбор дорожки.".into()));
    }
    let mut offset = None;
    let op = match t {
        "пауза на телевизоре"
        | "поставь фильм на паузу"
        | "поставь телевизор на паузу"
        | "приостанови фильм" => "Pause",
        "продолжи на телевизоре"
        | "продолжи фильм"
        | "сними фильм с паузы"
        | "продолжи просмотр" => "Unpause",
        "останови фильм" | "останови просмотр" => "Stop",
        "следующая серия" | "включи следующую серию" => {
            "NextTrack"
        }
        "предыдущая серия" | "включи предыдущую серию" => {
            "PreviousTrack"
        }
        "что идет на телевизоре" | "что сейчас на телевизоре" | "что мы смотрим" => {
            "what"
        }
        "сколько осталось до конца фильма" | "сколько осталось до конца серии" => {
            "remaining"
        }
        _ if t.starts_with("перемотай фильм вперед на ")
            || t.starts_with("перемотай фильм назад на ")
            || (t.starts_with("перемотай фильм на ") && t.ends_with(" назад")) =>
        {
            offset = Some(
                kolonka_station::commands::duration(&local::digits(t))?
                    * if t.contains("назад") { -1. } else { 1. },
            );
            "Seek"
        }
        _ if [
            "включи фильм ",
            "поставь фильм ",
            "включи сериал ",
            "поставь сериал ",
        ]
        .iter()
        .any(|k| t.starts_with(k)) =>
        {
            "play"
        }
        _ => return None,
    };
    let _lock = LOCK.lock().await;
    let result = async {
        let (_, cfg) = account("emby").await?;
        if op == "play" {
            let query = t.splitn(3, ' ').nth(2).context("missing title")?;
            start(
                app,
                home,
                &cfg,
                query,
                if t.contains(" сериал ") {
                    "Series"
                } else {
                    "Movie"
                },
            )
            .await
        } else {
            control(app, &cfg, op, offset).await
        }
    }
    .await;
    Some(
        result
            .unwrap_or_else(|_| "Emby не подтвердил действие. Проверь телевизор и профиль.".into()),
    )
}
#[test]
fn reject_ambiguous_or_other_screens() -> Result<()> {
    let cfg = json!({"device_internal_id":"42","tv_ip":"192.168.0.4","user_id":"profile"});
    let session = json!({"InternalDeviceId":42,"RemoteEndPoint":"192.168.0.4:5555","UserId":"profile","SupportsRemoteControl":true});
    let mut other = session.clone();
    other["RemoteEndPoint"] = json!("192.168.0.5");
    assert!(screen(&json!([other]), &cfg)?.is_none());
    assert!(screen(&json!([session]), &cfg)?.is_some());
    assert!(screen(&json!([session, session]), &cfg).is_err());
    let mut wrong = session;
    wrong["UserId"] = json!("another");
    assert!(screen(&json!([wrong]), &cfg).is_err());
    Ok(())
}
