//! Local commands shared by the panel and the station. Only finalized input is dispatched.
use super::*;
use chrono::{DateTime, Datelike, TimeZone, Timelike, Utc};
use chrono_tz::Tz;
use kolonka_station::{
    calendar::Calendar,
    commands::{self, Numbers},
    scheduler::timer_change,
};
use regex::Regex;
use rusqlite::{Connection, params};
use std::sync::LazyLock;
use workspace::{HOUSE, short};

pub static NUMBERS: LazyLock<Numbers> = LazyLock::new(|| {
    let mut words = HashMap::new();
    for (start, step, group) in [
        (
            0,
            1,
            "ноль один два три четыре пять шесть семь восемь девять десять одиннадцать двенадцать тринадцать четырнадцать пятнадцать шестнадцать семнадцать восемнадцать девятнадцать",
        ),
        (
            20,
            10,
            "двадцать тридцать сорок пятьдесят шестьдесят семьдесят восемьдесят девяносто",
        ),
        (
            100,
            100,
            "сто двести триста четыреста пятьсот шестьсот семьсот восемьсот девятьсот",
        ),
    ] {
        for (i, w) in group.split_whitespace().enumerate() {
            words.insert(w.to_owned(), start + i as u64 * step);
        }
    }
    for (w, n) in [
        ("одна", 1),
        ("одну", 1),
        ("одной", 1),
        ("две", 2),
        ("двух", 2),
        ("трижды", 3),
        ("пяти", 5),
        ("десяти", 10),
        ("ста", 100),
        ("двухсот", 200),
    ] {
        words.insert(w.to_owned(), n);
    }
    Numbers::new(words)
});
static CAL: LazyLock<Calendar> = LazyLock::new(|| {
    Calendar::new(
    "января февраля марта апреля мая июня июля августа сентября октября ноября декабря".split_whitespace().map(str::to_owned).collect(),
    "понедельник(?:ам)? вторник(?:ам)? сред[ау]|средам четверг(?:ам)? пятниц[ау]|пятницам суббот[ау]|субботам воскресенье|воскресеньям".split_whitespace().map(str::to_owned).collect()
).unwrap()
});
pub fn normal(text: &str) -> String {
    let lower = text
        .to_lowercase()
        .replace('ё', "е")
        .replace(['!', '?', '«', '»', '"', ';'], "");
    let out = lower
        .trim_matches([' ', '.', ','])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let bare = out
        .strip_prefix("алиса, ")
        .or_else(|| out.strip_prefix("алиса "))
        .unwrap_or(&out);
    bare.trim_start_matches("пожалуйста ")
        .trim_end_matches(" пожалуйста")
        .to_string()
}
pub fn digits(text: &str) -> String {
    NUMBERS.spoken(
        &text
            .replace("полтора часа", "90 минут")
            .replace("полчаса", "30 минут")
            .replace("четверть часа", "15 минут")
            .replace("полторы минуты", "90 секунд")
            .replace("полминуты", "30 секунд"),
    )
}
pub fn when(text: &str, tz: Tz, t: f64) -> Option<(f64, Value, String)> {
    let n = digits(&normal(text));
    if n.contains("минус ") || n.contains(" или ") {
        return None;
    }
    let (delta, rest) = commands::interval(&n);
    if let Some(delta) = delta {
        return (delta > 0. && delta < 366. * 86400.)
            .then(|| (t + delta, json!({}), normal(&rest)));
    }
    let here = DateTime::from_timestamp(t as i64, 0)?.with_timezone(&tz);
    let (target, days, rest) = CAL
        .parse(
            n,
            (here.year(), here.month(), here.day()),
            (here.hour(), here.minute()),
        )
        .ok()?;
    let (y, m, d, h, min) = target?;
    let due = tz
        .with_ymd_and_hms(y, m, d, h, min, 0)
        .earliest()?
        .timestamp() as f64;
    (due > t).then(|| {
        (
            due,
            if days.is_empty() {
                json!({})
            } else {
                json!({"days":days})
            },
            normal(&rest),
        )
    })
}
pub fn stamp(t: f64, tz: Tz) -> String {
    DateTime::from_timestamp(t as i64, 0)
        .map(|dt| dt.with_timezone(&tz).format("%d.%m в %H:%M").to_string())
        .unwrap_or_default()
}
fn simple(t: &str, tz: Tz) -> Option<String> {
    let local = Utc::now().with_timezone(&tz);
    match t {
        "что ты умеешь"|"помощь"=>Some("Могу поставить таймер, напомнить о деле, вести списки, читать заметки и управлять домашними устройствами.".into()),
        "время"
        | "время сейчас"
        | "сколько времени"
        | "который час"
        | "который сейчас час"
        | "сколько сейчас времени" => {
            Some(format!("Сейчас {}.", local.format("%H:%M")))
        }
        "какая сегодня дата"
        | "какой сегодня день"
        | "какое сегодня число"
        | "какой сегодня день недели" => {
            let day = [
                "понедельник",
                "вторник",
                "среда",
                "четверг",
                "пятница",
                "суббота",
                "воскресенье",
            ][local.weekday().num_days_from_monday() as usize];
            let month =
                "января февраля марта апреля мая июня июля августа сентября октября ноября декабря"
                    .split_whitespace()
                    .nth(local.month0() as usize)?;
            Some(format!("Сегодня {day}, {} {month}.", local.day()))
        }
        _ => calc::calculate(&digits(t)),
    }
}
fn remove_prefix<'a>(text: &'a str, prefix: &[&str]) -> Option<&'a str> {
    prefix
        .iter()
        .find_map(|p| text.strip_prefix(p))
        .map(|r| r.trim_matches([' ', ':', ',', '—']))
}
fn records(db: &Connection, home: &str, shared: bool, t: &str) -> Result<Option<String>> {
    for (kind, verbs, ok) in [
        (
            "shopping",
            &[
                "добавь в список покупок ",
                "добавь в покупки ",
                "купи ",
                "запиши в покупки ",
                "в список покупок ",
            ][..],
            "Добавила в покупки.",
        ),
        (
            "todo",
            &[
                "добавь задачу ",
                "добавь дело ",
                "создай задачу ",
                "добавь в список дел ",
                "запиши в дела ",
                "добавь в дела ",
            ],
            "Добавила в дела.",
        ),
        (
            "note",
            &[
                "запиши заметку ",
                "создай заметку ",
                "добавь заметку ",
                "заметка ",
                "запиши в заметки ",
            ],
            "Сохранила заметку.",
        ),
        (
            "fact",
            &["запомни что ", "запомни, что ", "запомни "],
            "Запомнила.",
        ),
    ] {
        if let Some(text) = remove_prefix(t, verbs) {
            if text.is_empty() {
                return Ok(Some("Что записать?".into()));
            }
            if kind == "fact" {
                db.execute("INSERT INTO memory(device,kind,title,body,source,created,updated) VALUES(?1,'fact',?2,?3,'explicit',?4,?4)",params![home,short(text,300),text,now()])?;
            } else {
                let parts = if kind == "shopping" {
                    text.split([',', ';'])
                        .flat_map(|p| p.split(" и "))
                        .map(str::trim)
                        .filter(|p| !p.is_empty())
                        .collect::<Vec<_>>()
                } else {
                    vec![text]
                };
                if parts.is_empty() || parts.len() > 40 {
                    return Ok(Some("Уточни список.".into()));
                }
                for title in parts {
                    db.execute(
                        "INSERT INTO items(device,kind,title,created) VALUES(?,?,?,?)",
                        params![home, kind, short(title, 1000), now()],
                    )?;
                }
            }
            return Ok(Some(ok.into()));
        }
    }
    let target = match t {
        "что купить"
        | "что нужно купить"
        | "список покупок"
        | "прочитай список покупок"
        | "что в списке покупок"
        | "покажи покупки" => "shopping",
        "мои дела"
        | "что в списке дел"
        | "какие у меня дела"
        | "мои задачи"
        | "список дел"
        | "прочитай список дел" => "todo",
        "мои заметки" | "прочитай заметки" | "покажи заметки" | "последние заметки" => {
            "note"
        }
        "что ты помнишь" | "что ты обо мне помнишь" | "что ты запомнила" => {
            "memory"
        }
        _ => "",
    };
    if !target.is_empty() {
        let rows = if target == "memory" {
            db::rows(
                db,
                &format!(
                    "SELECT title FROM memory WHERE {HOUSE} AND status='active' ORDER BY updated DESC LIMIT 10"
                ),
                params![home, shared],
            )?
        } else {
            db::rows(
                db,
                &format!(
                    "SELECT title FROM items WHERE {HOUSE} AND done=0 AND kind=?3 ORDER BY id LIMIT 30"
                ),
                params![home, shared, target],
            )?
        };
        let titles = rows.iter().map(|r| s(&r["title"])).collect::<Vec<_>>();
        return Ok(Some(if titles.is_empty() {
            "Пока пусто.".into()
        } else {
            format!("{}.", titles.join(", "))
        }));
    }
    if let Some(title) = remove_prefix(
        t,
        &[
            "вычеркни из списка покупок ",
            "удали из покупок ",
            "купил ",
            "купила ",
        ],
    ) {
        let items = db::rows(
            db,
            &format!("SELECT id,title FROM items WHERE {HOUSE} AND done=0 AND kind='shopping'"),
            params![home, shared],
        )?;
        let matches: Vec<_> = items
            .iter()
            .filter(|r| normal(s(&r["title"])) == title)
            .collect();
        if let [item] = matches.as_slice() {
            db.execute("UPDATE items SET done=1 WHERE id=?", [int(&item["id"])])?;
            return Ok(Some("Вычеркнула.".into()));
        }
        return Ok(Some("Уточни, что вычеркнуть из списка покупок.".into()));
    }
    Ok(None)
}
fn timers(db: &Connection, home: &str, shared: bool, t: &str, tz: Tz) -> Result<Option<String>> {
    let at = now();
    if matches!(
        t,
        "стоп" | "остановись" | "отбой" | "хватит" | "выключи сигнал"
    ) {
        db.execute(&format!("UPDATE outbox SET status='dismissed' WHERE {HOUSE} AND status IN ('sent','pending') AND job_id IN (SELECT id FROM jobs WHERE status IN ('notifying','ringing'))"),params![home,shared])?;
        db.execute(
            &format!(
                "UPDATE jobs SET status='done' WHERE {HOUSE} AND status IN ('notifying','ringing')"
            ),
            params![home, shared],
        )?;
        return Ok(Some(String::new()));
    }
    let digits = digits(t);
    let text = digits.as_str();
    if matches!(
        text,
        "таймеры"
            | "покажи таймеры"
            | "какие у меня таймеры"
            | "напоминания"
            | "покажи напоминания"
            | "покажи будильники"
            | "мои напоминания"
            | "мои будильники"
            | "будильники"
            | "что запланировано"
            | "сколько осталось на таймере"
    ) {
        let kind = if text.contains("таймер") {
            "timer"
        } else if text.contains("будильник") {
            "alarm"
        } else if text.contains("напоминани") {
            "reminder"
        } else {
            ""
        };
        let rows = db::rows(
            db,
            &format!(
                "SELECT kind,label,due,status,remaining FROM jobs WHERE {HOUSE} AND status IN ('active','paused') AND (?3='' OR kind=?3) ORDER BY due LIMIT 10"
            ),
            params![home, shared, kind],
        )?;
        let values = rows
            .iter()
            .map(|r| {
                let when = if r["status"] == "paused" {
                    "на паузе".into()
                } else {
                    stamp(r["due"].as_f64().unwrap_or_default(), tz)
                };
                format!("{} — {when}", s(&r["label"]))
            })
            .collect::<Vec<_>>();
        return Ok(Some(if values.is_empty() {
            "Нет активных заданий.".into()
        } else {
            format!("{}.", values.join(". "))
        }));
    }
    static CHANGE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(отмени|удали|выключи|приостанови|поставь на паузу|возобнови|продолжи|останови) (таймер|будильник|напоминание)(?: (.*))?$").unwrap()
    });
    if let Some(m) = CHANGE.captures(text) {
        let kind = match &m[2] {
            "таймер" => "timer",
            "будильник" => "alarm",
            _ => "reminder",
        };
        let action = match &m[1] {
            "приостанови" | "поставь на паузу" => "pause",
            "возобнови" | "продолжи" => "resume",
            _ => "cancel",
        };
        let label = m.get(3).map_or("", |p| p.as_str());
        let items = db::rows(
            db,
            &format!(
                "SELECT id,status,label,due,remaining FROM jobs WHERE {HOUSE} AND kind=?3 AND status IN ('active','paused')"
            ),
            params![home, shared, kind],
        )?;
        let found: Vec<_> = items
            .iter()
            .filter(|r| label.is_empty() || normal(s(&r["label"])) == label)
            .collect();
        let [job] = found.as_slice() else {
            return Ok(Some(
                if found.is_empty() {
                    "Такого задания нет."
                } else {
                    "Уточни название задания."
                }
                .into(),
            ));
        };
        let id = int(&job["id"]);
        if action == "cancel" {
            db.execute("UPDATE jobs SET status='cancelled' WHERE id=?", [id])?;
            db.execute("UPDATE outbox SET status='cancelled' WHERE job_id=? AND status IN ('sent','pending')",[id])?;
            return Ok(Some("Отменила.".into()));
        }
        let Some(change) = timer_change(
            action,
            s(&job["status"]),
            at,
            job["due"].as_f64().unwrap_or_default(),
            job["remaining"].as_f64().unwrap_or_default(),
            0.,
        )
        .ok()
        .flatten() else {
            return Ok(Some("Сейчас это действие недоступно.".into()));
        };
        db.execute("UPDATE jobs SET due=coalesce(?,due),remaining=coalesce(?,remaining),status=coalesce(?,status) WHERE id=?",params![change.due,change.remaining,change.status,id])?;
        return Ok(Some(
            if action == "pause" {
                "На паузе."
            } else {
                "Продолжила."
            }
            .into(),
        ));
    }
    let cmd = remove_prefix(
        text,
        &[
            "поставь ",
            "заведи ",
            "запусти ",
            "установи ",
            "создай ",
            "включи ",
        ],
    )
    .unwrap_or(text);
    let (kind, default, interval) = if let Some(r) = cmd.strip_prefix("таймер") {
        ("timer", "Таймер", r)
    } else if let Some(r) = cmd
        .strip_prefix("будильник")
        .or_else(|| cmd.strip_prefix("разбуди меня"))
        .or_else(|| cmd.strip_prefix("разбуди"))
    {
        ("alarm", "Будильник", r)
    } else if let Some(r) = cmd
        .strip_prefix("напомни мне")
        .or_else(|| cmd.strip_prefix("напоминание"))
        .or_else(|| cmd.strip_prefix("напомни"))
    {
        ("reminder", "Напоминание", r)
    } else {
        return Ok(None);
    };
    let interval = interval.trim();
    let schedule = if kind == "timer" {
        let v = if interval.starts_with("на ") {
            interval.to_owned()
        } else {
            format!("на {interval}")
        };
        when(&v, tz, at)
    } else {
        when(interval, tz, at)
    };
    let Some((due, recur, title)) = schedule else {
        return Ok(Some("Уточни время.".into()));
    };
    if kind == "reminder" && title.is_empty() {
        return Ok(Some("О чём напомнить?".into()));
    }
    let label = if title.is_empty() {
        default.to_owned()
    } else {
        short(&title, 500)
    };
    db.execute(
        "INSERT INTO jobs(device,kind,label,due,recurrence,created) VALUES(?,?,?,?,?,?)",
        params![home, kind, label, due, recur.to_string(), at],
    )?;
    Ok(Some(format!("{default} поставлен на {}.", stamp(due, tz))))
}
pub async fn respond(
    app: &App,
    owner: &str,
    auth: Option<&panel::User>,
    text: &str,
    isolated: bool,
) -> Reply<Option<String>> {
    let zone = jobs::zone(app);
    let t = spoken::canonical(&normal(text));
    if t == "отмени вопрос" {
        return Ok(Some("Ничего не меняла.".into()));
    }
    if let Some(answer) = simple(&t, zone) {
        return Ok(Some(answer));
    }
    if isolated {
        return Ok(None);
    }
    let home = auth.map_or(owner, |u| u.home.as_str());
    let dialog_key = auth.map_or_else(
        || format!("station:{home}"),
        |u| format!("panel:{}", hex(&sha256(u.session.as_bytes()))),
    );
    if let Some(answer) = torrmon::route(app, &dialog_key, &t).await {
        return Ok(Some(answer));
    }
    let identity = owner.to_owned();
    let combined = spoken::chain(&t);
    let command = combined
        .as_ref()
        .map_or_else(|| t.clone(), |(timer, _)| timer.clone());
    let ids = app.peers.ids();
    let actor = auth.cloned();
    let local = app
        .db
        .run(move |db| {
            let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            if let Some(u) = actor.as_ref() {
                u.require(&tx)?;
            }
            let (home, shared) = db::household(&tx, &identity, ids)?;
            let t = command.as_str();
            if actor.is_none()
                && let Some(answer) = observations::respond(&tx, &identity, t)?
            {
                tx.commit()?;
                return Ok(Some(answer));
            }
            if let Some(query) = remove_prefix(
                t,
                &[
                    "что ты помнишь про ",
                    "что ты знаешь про меня и ",
                    "найди в памяти ",
                    "что ты помнишь о ",
                ],
            ) {
                let user = panel::User {
                    owner: identity,
                    role: String::new(),
                    home,
                    shared,
                    session: String::new(),
                };
                let found = memory::search(&tx, &user, query, "", None)?;
                let facts = found
                    .iter()
                    .take(4)
                    .map(|v| s(&v["title"]))
                    .collect::<Vec<_>>()
                    .join(". ");
                return Ok(Some(if facts.is_empty() {
                    "В памяти ничего не нашла.".into()
                } else {
                    facts
                }));
            }
            let answer = if let Some(v) = records(&tx, &home, shared, t)? {
                Some(v)
            } else {
                timers(&tx, &home, shared, t, zone)?
            };
            tx.commit()?;
            Ok(answer)
        })
        .await?;
    if let Some(mut v) = local {
        if let Some((_, track)) = combined
            && v.starts_with("Таймер поставлен")
            && let Some(play) = player::route(app, home, &track).await
            && !play.is_empty()
        {
            v.push(' ');
            v.push_str(&play);
        }
        return Ok(Some(v));
    }
    if let Some(v) = scenario::voice(app, home, &t).await? {
        return Ok(Some(v));
    }
    if let Some(reply) = web::summary(app, &t).await {
        return Ok(Some(reply));
    }
    if let Some(out) = agenda::voice(app, home, &t).await {
        return Ok(Some(out));
    }
    if let Some(out) = emby::route(app, home, &t).await {
        return Ok(Some(out));
    }
    if let Some(out) = devices::route(app, home, &t).await {
        return Ok(Some(out));
    }
    if let Some(out) = player::route(app, home, &t).await {
        return Ok(Some(out));
    }
    Ok(None)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schedule_and_scope() -> Result<()> {
        let db = Connection::open_in_memory()?;
        db.execute_batch(schema::CREATE)?;
        let tz = chrono_tz::Europe::Moscow;
        assert!(timers(&db, "one", false, "поставь таймер на пять минут", tz)?.is_some());
        assert!(
            timers(&db, "two", false, "отмени таймер", tz)?
                .unwrap()
                .contains("нет")
        );
        let row = db::rows(&db, "SELECT due,created,status FROM jobs", [])?
            .pop()
            .unwrap();
        assert_eq!(row["status"], "active");
        assert_eq!(
            row["due"].as_f64().unwrap() - row["created"].as_f64().unwrap(),
            300.
        );
        timers(&db, "one", false, "приостанови таймер", tz)?;
        assert_eq!(
            db.query_row("SELECT status FROM jobs", [], |r| r.get::<_, String>(0))?,
            "paused"
        );
        assert_eq!(
            simple("сколько будет два плюс три", tz).as_deref(),
            Some("5.")
        );
        Ok(())
    }
}

#[test]
fn spoken_schedules() -> Result<()> {
    let db = Connection::open_in_memory()?;
    db.execute_batch(schema::CREATE)?;
    let tz = chrono_tz::Europe::Moscow;
    let mut failures = vec![];
    let mut checked = 0;
    for line in include_str!("../../../tests/spoken_examples.txt").lines() {
        let mut fields = line.split('|');
        let Some(spec) = fields.next() else { continue };
        let mut parts = spec.split(':');
        let kind = parts.next().unwrap_or("");
        if !matches!(
            kind,
            "timer"
                | "alarm"
                | "reminder"
                | "offer"
                | "none"
                | "note"
                | "shopping"
                | "read"
                | "music"
                | "film"
        ) {
            continue;
        }
        checked += 1;
        let pending = follow::Questions::default();
        db.execute("DELETE FROM jobs", [])?;
        let before = now();
        db.execute("DELETE FROM items", [])?;
        let mut media = None;
        let mut listed = false;
        let mut prompt = false;
        let mut input = String::new();
        for turn in fields {
            input = spoken::canonical(&pending.take("test", turn));
            prompt = pending.prompt("test", &input).is_some();
            if prompt {
                continue;
            }
            if let Some((timer, track)) = spoken::chain(&input) {
                media = spoken::play_command(&track);
                input = timer;
            } else if let Some(command) = spoken::play_command(&input) {
                media = Some(command);
                continue;
            }
            if let Some(reply) = records(&db, "test", false, &input)? {
                listed = reply == "Пока пусто.";
                continue;
            }
            if let Some(reply) = timers(&db, "test", false, &input, tz)? {
                pending.after("test", &input, &reply);
            }
        }
        let jobs = db::rows(&db, "SELECT * FROM jobs", [])?;
        let ok = match kind {
            "offer" => prompt && jobs.is_empty(),
            "film" => {
                jobs.is_empty() && input.starts_with("включи фильм ") && input.ends_with("форсаж")
            }
            "music" => {
                let command = parts.next().unwrap();
                media == command.split('+').next()
                    && if command.contains("+timer") {
                        jobs.len() == 1
                            && jobs[0]["kind"] == "timer"
                            && (jobs[0]["due"].as_f64().unwrap()
                                - before
                                - parts.next().unwrap().parse::<f64>()?)
                            .abs()
                                < 1.
                    } else {
                        jobs.is_empty()
                    }
            }
            "none" => {
                media.is_none()
                    && !input.starts_with("включи фильм ")
                    && jobs.is_empty()
                    && db::rows(&db, "SELECT kind FROM items", [])?.is_empty()
            }
            "read" => listed && jobs.is_empty(),
            "note" | "shopping" => {
                let items = db::rows(&db, "SELECT kind,title FROM items ORDER BY id", [])?;
                let names = items.iter().map(|i| s(&i["title"])).collect::<Vec<_>>();
                jobs.is_empty()
                    && items.iter().all(|i| i["kind"] == kind)
                    && names.join(",") == parts.next().unwrap_or("")
            }
            _ if jobs.len() == 1 && jobs[0]["kind"] == kind => {
                let due = jobs[0]["due"].as_f64().unwrap();
                if kind == "alarm" {
                    let tomorrow = DateTime::from_timestamp(before as i64, 0)
                        .unwrap()
                        .with_timezone(&tz)
                        .date_naive()
                        + chrono::Days::new(1);
                    let when = DateTime::from_timestamp(due as i64, 0)
                        .unwrap()
                        .with_timezone(&tz);
                    when.date_naive() == tomorrow
                        && when.format("%H:%M").to_string() == spec.trim_start_matches("alarm:")
                } else {
                    let secs = parts.next().unwrap().parse::<f64>()?;
                    (due - before - secs).abs() < 1.
                        && parts.next().is_none_or(|label| jobs[0]["label"] == label)
                }
            }
            _ => false,
        };
        if !ok {
            failures.push(format!("{line} -> {input} ({} jobs)", jobs.len()));
        }
    }
    assert_eq!(checked, 247);
    assert!(
        failures.is_empty(),
        "{} out of {checked} failed\n{}",
        failures.len(),
        failures.join("\n")
    );
    Ok(())
}
