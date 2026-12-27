//! Calendar display and household status. External inputs have independent timeouts.
use super::*;
use chrono::{DateTime, Datelike, Days, NaiveDate, NaiveDateTime, TimeZone, Utc};
use chrono_tz::Tz;
use panel::User;
use rusqlite::{Connection, params};
use std::collections::BTreeSet;
use workspace::HOUSE;
pub fn week(app: &Bridge, db: &Connection, u: &User) -> Result<Vec<Value>> {
    let tz = jobs::zone(app);
    let lower = now();
    let start = Utc::now().with_timezone(&tz).date_naive();
    let upper = tz
        .from_local_datetime(&(start + Days::new(7)).and_hms_opt(0, 0, 0).unwrap())
        .earliest()
        .context("invalid date")?
        .timestamp() as f64;
    let mut entries = BTreeSet::new();
    let sql = format!(
        "SELECT kind,label,due,recurrence FROM jobs WHERE {HOUSE} AND status='active' AND kind IN ('alarm','reminder','action') UNION ALL SELECT 'plan' AS kind,label,due,'{{}}' AS recurrence FROM plans WHERE {HOUSE} AND status='planned'"
    );
    for r in db::rows(db, &sql, params![u.home, u.shared])? {
        let mut at = r["due"].as_f64().unwrap_or_default();
        let rec: Value = serde_json::from_str(s(&r["recurrence"])).unwrap_or_default();
        for _ in 0..8 {
            if at >= upper {
                break;
            }
            if at >= lower {
                entries.insert((
                    at as i64,
                    s(&r["label"]).to_owned(),
                    s(&r["kind"]).to_owned(),
                ));
            }
            if rec.as_object().is_none_or(|o| o.is_empty()) {
                break;
            }
            let Some(next) = jobs::repeat(at, &rec, at.max(lower - 0.001), tz) else {
                break;
            };
            at = next;
        }
    }
    let mut days = vec![];
    for i in 0..7 {
        let day = start + Days::new(i);
        let n = day.weekday().num_days_from_monday() as usize;
        let weekday = [
            "понедельник",
            "вторник",
            "среда",
            "четверг",
            "пятница",
            "суббота",
            "воскресенье",
        ][n];
        let short = ["пн", "вт", "ср", "чт", "пт", "сб", "вс"][n];
        let month =
            "января февраля марта апреля мая июня июля августа сентября октября ноября декабря"
                .split_whitespace()
                .nth(day.month0() as usize)
                .unwrap();
        let events: Vec<_> = entries
            .iter()
            .filter_map(|(t, title, kind)| {
                let local = DateTime::from_timestamp(*t, 0)?.with_timezone(&tz);
                (local.date_naive() == day).then(
                    || json!({"kind":kind,"label":title,"time":local.format("%H:%M").to_string()}),
                )
            })
            .collect();
        days.push(json!({"date":day.to_string(),"short":short,"weekday":weekday,"label":format!("{} {month}",day.day()),"events":events}));
    }
    Ok(days)
}
pub fn weekly(db: &Connection, home: &str) -> Result<String> {
    let data = db::rows(
        db,
        "SELECT kind,count(*) AS n FROM events WHERE device=? AND ts>=? GROUP BY kind ORDER BY n DESC",
        params![home, now() - 7. * 86400.],
    )?;
    let mut lines = vec![];
    for r in data.into_iter().take(8) {
        let label = match s(&r["kind"]) {
            "job_done" => "Выполнено заданий",
            "job_failed" => "Не удалось выполнить",
            "vacuum_done" => "Уборок",
            "lotok_clean" => "Очисток лотка",
            "lotok_visit" => "Посещений лотка",
            "device_offline" => "Отключений",
            "device_online" => "Подключений",
            k => k,
        };
        lines.push(format!("{label} — {}", int(&r["n"])));
    }
    Ok(if lines.is_empty() {
        "За неделю в журнале дома нет событий.".into()
    } else {
        format!("За неделю. {}.", lines.join(". "))
    })
}
fn date_time(v: &str, from: Tz, to: Tz) -> Option<DateTime<Tz>> {
    let value = v.trim_end_matches('Z');
    if value.len() == 8 {
        let day = NaiveDate::parse_from_str(value, "%Y%m%d").ok()?;
        return to
            .from_local_datetime(&day.and_hms_opt(0, 0, 0)?)
            .earliest();
    }
    let point = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%S").ok()?;
    if v.ends_with('Z') {
        Some(Utc.from_utc_datetime(&point).with_timezone(&to))
    } else {
        Some(
            from.from_local_datetime(&point)
                .earliest()?
                .with_timezone(&to),
        )
    }
}
fn occurs(start: NaiveDate, day: NaiveDate, rule: &str) -> bool {
    if start > day {
        return false;
    }
    let parts: HashMap<_, _> = rule.split(';').filter_map(|v| v.split_once('=')).collect();
    if let Some(until) = parts
        .get("UNTIL")
        .and_then(|v| v.get(..8))
        .and_then(|s| NaiveDate::parse_from_str(s, "%Y%m%d").ok())
        && day > until
    {
        return false;
    }
    let delta = (day - start).num_days();
    let interval = parts
        .get("INTERVAL")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1);
    let n = match parts.get("FREQ").copied() {
        Some("DAILY") => delta,
        Some("WEEKLY") => {
            let code = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
                [day.weekday().num_days_from_monday() as usize];
            if !parts
                .get("BYDAY")
                .map_or(start.weekday() == day.weekday(), |s| {
                    s.split(',').any(|d| d == code)
                })
            {
                return false;
            }
            (delta + i64::from(start.weekday().num_days_from_monday())) / 7
        }
        Some("MONTHLY") if start.day() == day.day() => {
            i64::from((day.year() - start.year()) * 12 + day.month() as i32 - start.month() as i32)
        }
        Some("YEARLY") if (start.month(), start.day()) == (day.month(), day.day()) => {
            i64::from(day.year() - start.year())
        }
        _ => return start == day,
    };
    n % interval == 0
        && parts
            .get("COUNT")
            .and_then(|s| s.parse::<i64>().ok())
            .is_none_or(|c| n / interval < c)
}
fn calendar_lines(ics: &str, day: NaiveDate, tz: Tz) -> Vec<String> {
    let mut items = vec![];
    let input = ics
        .replace("\r\n", "\n")
        .replace("\n ", "")
        .replace("\n\t", "");
    for block in input.split("BEGIN:VEVENT").skip(1) {
        let Some((event, _)) = block.split_once("END:VEVENT") else {
            continue;
        };
        let mut from = tz;
        let mut title = "Событие";
        let (mut when, mut rule) = ("", "");
        let mut skip = false;
        for line in event.lines() {
            let Some((k, v)) = line.split_once(':') else {
                continue;
            };
            match k.split(';').next().unwrap_or_default() {
                "DTSTART" => {
                    if let Some(zone) = k
                        .split(';')
                        .find_map(|s| s.strip_prefix("TZID="))
                        .and_then(|s| s.parse().ok())
                    {
                        from = zone;
                    }
                    when = v;
                }
                "SUMMARY" => title = v,
                "STATUS" if v == "CANCELLED" => skip = true,
                "RRULE" => rule = v,
                "EXDATE"
                    if v.split(',')
                        .any(|d| date_time(d, from, tz).is_some_and(|t| t.date_naive() == day)) =>
                {
                    skip = true
                }
                _ => {}
            }
        }
        if skip {
            continue;
        }
        if let Some(start) = date_time(when, from, tz)
            && occurs(start.date_naive(), day, rule)
        {
            let clock = if when.len() == 8 {
                "Весь день".to_owned()
            } else {
                start.format("%H:%M").to_string()
            };
            let title = workspace::short(&title.replace("\\,", ",").replace("\\n", " "), 250);
            items.push((start.time(), format!("{clock} — {title}")));
        }
    }
    items.sort();
    items.into_iter().take(10).map(|(_, s)| s).collect()
}
async fn calendar(app: &Bridge, link: &str) -> Result<String> {
    let url = url::Url::parse(link)?;
    ensure!(
        url.scheme() == "https" && url.username().is_empty() && url.password().is_none(),
        "invalid calendar URL"
    );
    let mut res = app
        .web
        .get(url)
        .timeout(Duration::from_secs(6))
        .send()
        .await?
        .error_for_status()?;
    let mut data = vec![];
    while let Some(part) = res.chunk().await? {
        ensure!(data.len() + part.len() <= 2_000_000, "calendar too large");
        data.extend_from_slice(&part);
    }
    let tz = jobs::zone(app);
    let lines = calendar_lines(
        std::str::from_utf8(&data)?,
        Utc::now().with_timezone(&tz).date_naive(),
        tz,
    );
    ensure!(!lines.is_empty(), "empty calendar");
    Ok(format!("Календарь на сегодня: {}", lines.join(". ")))
}
async fn weather(app: &Bridge) -> Result<String> {
    let v: Value = app
        .web
        .get("https://api.open-meteo.com/v1/forecast")
        .query(&[
            ("latitude", "55.47574"),
            ("longitude", "37.53836"),
            ("current", "temperature_2m,weather_code"),
            ("timezone", "auto"),
        ])
        .timeout(Duration::from_secs(3))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let temp = v["current"]["temperature_2m"]
        .as_f64()
        .context("missing temperature")?;
    ensure!((-100.0..=65.0).contains(&temp), "invalid temperature");
    let description = match int(&v["current"]["weather_code"]) {
        0 => "ясно",
        1 | 2 => "переменная облачность",
        3 => "пасмурно",
        45 | 48 => "туман",
        51..=57 => "морось",
        61..=67 | 80..=82 => "дождь",
        71..=77 | 85 | 86 => "снег",
        95..=99 => "гроза",
        _ => "облачно",
    };
    Ok(format!("Сейчас {temp:.0} °C, {description}"))
}
pub async fn today(app: App, user: User) -> Reply {
    let id = user.home.clone();
    let who = user.clone();
    let link = app
        .db
        .run(move |db| {
            who.require(db)?;
            Ok(db::setting(db, &who.home, "calendar_ics")?)
        })
        .await?;
    let cache_key = hex(&sha256(json!([id, link]).to_string().as_bytes()));
    let cached = app
        .brief
        .lock()
        .unwrap()
        .get(&cache_key)
        .filter(|(t, _)| *t > now())
        .map(|(_, v)| v.clone());
    let extras = if let Some(v) = cached {
        v
    } else {
        let (weather, calendar) = tokio::join!(weather(&app), calendar(&app, s(&link)));
        let value = json!({"weather":weather.ok(),"calendar":calendar.ok(),"timezone":app.cfg["device"]["timezone"]});
        let mut cache = app.brief.lock().unwrap();
        cache.retain(|_, (t, _)| *t > now());
        cache.insert(cache_key, (now() + 180., value.clone()));
        value
    };
    let a = app.clone();
    let result = app
        .db
        .run(move |db| {
            user.require(db)?;
            if db::setting(db, &user.home, "calendar_ics")? != link {
                return Err(panel::conflict());
            }
            let mut current = workspace::today(&a, db, &user)?;
            current
                .as_object_mut()
                .unwrap()
                .extend(extras.as_object().unwrap().clone());
            current["agenda"] = json!(week(&a, db, &user)?);
            Ok(current)
        })
        .await?;
    Ok(([("cache-control", "no-store")], Json(result)).into_response())
}
#[test]
fn timezone_and_repeats() {
    let tz = chrono_tz::Europe::Moscow;
    let day = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
    let data = "BEGIN:VEVENT\r\nDTSTART:20261220T213000Z\r\nRRULE:FREQ=WEEKLY;BYDAY=MO\r\nSUMMARY:Проверка\r\n  календаря\r\nEND:VEVENT";
    assert_eq!(
        calendar_lines(data, day, tz),
        vec!["00:30 — Проверка календаря"]
    );
}

pub async fn report(app: &App, home: &str, kind: &str) -> Result<String> {
    let (device, tag) = (home.to_owned(), kind.to_owned());
    let ids = app.peers.ids();
    let ref_app = app.clone();
    let (summary, link) = app
        .db
        .run(move |db| {
            let (home, shared) = db::household(db, &device, ids)?;
            if tag == "weekly" {
                return Ok((weekly(db, &home)?, Value::Null));
            }
            let u = User {
                owner: device,
                home: home.clone(),
                role: String::new(),
                session: String::new(),
                shared,
            };
            let days = week(&ref_app, db, &u)?;
            let tomorrow = matches!(tag.as_str(), "evening" | "tomorrow");
            let day = &days[usize::from(tomorrow)];
            let events: Vec<_> = day["events"]
                .as_array()
                .into_iter()
                .flatten()
                .take(6)
                .map(|v| format!("{} — {}", s(&v["time"]), s(&v["label"])))
                .collect();
            let mut msg = format!(
                "{} {}, {}. ",
                if tomorrow {
                    "Завтра"
                } else {
                    "Сегодня"
                },
                s(&day["weekday"]),
                s(&day["label"])
            );
            if events.is_empty() {
                msg += "В расписании нет событий.";
            } else {
                msg += &events.join(". ");
                msg.push('.');
            }
            if matches!(tag.as_str(), "briefing" | "evening") {
                let status = workspace::today(&ref_app, db, &u)?;
                msg += &format!(
                    " Дел в списке — {}, покупок — {}.",
                    int(&status["todos"]),
                    int(&status["shopping"])
                );
            }
            Ok((msg, db::setting(db, &home, "calendar_ics")?))
        })
        .await
        .map_err(|_| anyhow::anyhow!("agenda unavailable"))?;
    let mut summary = summary;
    if matches!(kind, "briefing" | "today") {
        let (meteo, events) = tokio::join!(weather(app), calendar(app, s(&link)));
        for value in [meteo, events].into_iter().flatten() {
            summary.push(' ');
            summary.push_str(&value);
        }
    }
    Ok(summary)
}
pub async fn voice(app: &App, home: &str, t: &str) -> Option<String> {
    let kind = match t {
        "что у меня сегодня"
        | "какие планы на сегодня"
        | "что сегодня по плану"
        | "планы на сегодня" => "today",
        "планы на завтра" | "какие планы на завтра" | "что у меня завтра" => {
            "tomorrow"
        }
        "итоги недели" | "итог недели" | "отчет за неделю" => {
            "weekly"
        }
        "доброе утро" | "утренняя сводка" | "расскажи о предстоящем дне" => {
            "briefing"
        }
        "вечерняя сводка" | "итоги дня" => "evening",
        "погода"
        | "какая погода"
        | "какая сегодня погода"
        | "погода на сегодня"
        | "сколько градусов на улице" => {
            return Some(
                weather(app)
                    .await
                    .unwrap_or_else(|_| "Погода сейчас недоступна.".into()),
            );
        }
        _ => return None,
    };
    Some(
        report(app, home, kind)
            .await
            .unwrap_or_else(|_| "Сейчас не получилось прочитать расписание.".into()),
    )
}
