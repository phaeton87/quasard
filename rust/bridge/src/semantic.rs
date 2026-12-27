//! The local planner can select a single whitelisted template. It never
//! executes a tool, supplies a URL, or invents the argument of a command.
use super::*;
use regex::Regex;
use std::sync::LazyLock;
#[path = "vocabulary.rs"]
mod vocabulary;
use vocabulary::*;

pub struct Proposal {
    pub command: String,
    pub action: bool,
    pub voice_only: bool,
    pub confirm: bool,
}
fn patterns(table: &[(&'static str, &str)]) -> Vec<(&'static str, Regex)> {
    table
        .iter()
        .map(|(k, v)| (*k, Regex::new(&format!(r"\b(?:{v})\b")).unwrap()))
        .collect()
}
static CATEGORIES: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| patterns(CUES));
static INTENT: LazyLock<Vec<(&str, Regex)>> = LazyLock::new(|| patterns(EVIDENCE));
fn domains(input: &str) -> Vec<&'static str> {
    static SKIP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
        r"(?:{BLOCK})|^(?:{SMALL_TALK})$|^(?:(?:а |скажи |расскажи )?(?:чем отлича\w+|в чем разница|какого цвета|из чего (?:состо\w+|сделан\w*)|как (?:работа\w+|устроен\w*|образу\w+)|кто (?:изобрел|открыл|написал|придумал))|как (?:можно |мне )?\w+ть|расскажи про|что такое)\b"
    )).unwrap()
    });
    let text = local::normal(input);
    if !(3..=220).contains(&input.chars().count())
        || input.contains(['«', '»', '"', '“', '”', '{', '}', '<', '>', '\n', ';'])
        || SKIP.is_match(&text)
    {
        return vec![];
    }
    CATEGORIES
        .iter()
        .filter_map(|(name, re)| re.is_match(&text).then_some(*name))
        .collect()
}
fn validate(input: &str, data: &Value) -> Option<Proposal> {
    if data.as_object()?.len() != 2 {
        return None;
    }
    let key = data["action"].as_str()?;
    let arg = data["arg"].as_str()?;
    let domain = key.split_once('_')?.0;
    let matched = domains(input);
    if !matched.contains(&domain) {
        return None;
    }
    let template = prompt::COMMAND
        .lines()
        .skip(1)
        .filter_map(|x| x.split_once('='))
        .find(|(k, _)| *k == key)?
        .1;
    let original = local::normal(input);
    let part = local::normal(arg);
    let phrase = original.as_str();
    let is_read = READ.contains(&key);
    if template.contains("{}") == arg.is_empty() {
        return None;
    }
    if !arg.is_empty() {
        static FORMAT: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\w+(?:[ :.,-]+\w+)*$").unwrap());
        static INJECTION: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"\b(?:панел\w*|отключи|включи|запусти|выключи|очисти|удали|отмени|напомни|останови|поставь|сотри|разбуди)\b").unwrap()
        });
        if arg.chars().count() > 100
            || !FORMAT.is_match(arg)
            || INJECTION.is_match(&part)
            || !Regex::new(&format!(r"(?i)\b{}\b", regex::escape(arg)))
                .ok()?
                .is_match(input)
        {
            return None;
        }
        if domain == "robot" {
            devices::room(&part)?;
        }
        if matches!(
            key,
            "timer_start" | "video_seek_back" | "video_seek_forward"
        ) {
            spoken::duration(&part)?;
        }
        if key == "sound_level"
            && !matches!(
                local::digits(&part).as_str(),
                "0" | "ноль" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "10"
            )
        {
            return None;
        }
    }
    let re = |pattern: &str| Regex::new(pattern).unwrap().is_match(phrase);
    if matches!(key, "timer_pause_all" | "timer_resume_all")
        && (!re(r"\b(?:все|всех|всем|каждый)\b")
            || re(r"\b(?:только|работающ\w*|остановлен\w*|котор\w*)\b"))
    {
        return None;
    }
    if !match key {
        "day_today" => re("сегодня|день"),
        "day_tomorrow" => re("завтра"),
        "day_week" => re("недел"),
        _ => true,
    } {
        return None;
    }
    if !is_read {
        if (input.contains('?') && !re(r"^(?:ты )?(?:можешь|сможешь) "))
            || input.contains("..")
            || input.contains('…')
            || re(r"\b(?:ли|наверное|может|возможно|вдруг|оба)\b")
            || (!matches!(domain, "alarm" | "timer" | "reminder")
                && re(r"\b(?:кажд\w*|ежедневно|завтра|через|после|позже|сначала|когда)\b"))
            || (!key.ends_with("_all") && re(r"\b(?:все|всех|всем|каждый)\b"))
            || (domain == "sound" && matched.contains(&"video"))
            || (domain == "robot"
                && phrase
                    .split_whitespace()
                    .any(|w| devices::room(w).is_some() && w != part))
        {
            return None;
        }
        let outside = phrase.replacen(&part, "", 1);
        if outside.contains(|c: char| c.is_ascii_digit()) {
            return None;
        }
        if matches!(key,"alarm_start"|"reminder_add"|"timer_start"|"video_seek_back"|"video_seek_forward")
         && Regex::new(r"\b(?:сегодня|завтра|послезавтра|утром|вечером|ночью|ежедневно|кажд\w*|полчаса|четверть|полтора|пол|половин\w*|час\w*|минут\w*|секунд\w*|понедельник\w*|вторник\w*|сред[ау]|четверг\w*|пятниц\w*|суббот\w*|воскресень\w*)\b").unwrap().is_match(&outside) {return None}
        if matched.iter().any(|other| {
            *other != domain
                && !(domain == "sound" && *other == "music")
                && matches!(
                    *other,
                    "robot"
                        | "tray"
                        | "video"
                        | "music"
                        | "scene"
                        | "sound"
                        | "todo"
                        | "shop"
                        | "note"
                        | "alarm"
                        | "reminder"
                        | "focus"
                )
        }) {
            return None;
        }
        if matches!(key, "video_on" | "video_off")
            && (!re(r"\b(?:телик\w*|телек\w*|телевизор\w*|тв|экран\w*)\b")
                || re(r"\b(?:субтитр\w*|фильм\w*|сери\w*|озвучк\w*|видео|эмби|emby|кино)\b"))
        {
            return None;
        }
        if key == "music_wave" && !re(r"\bмо[юяей] волн\w*\b") {
            return None;
        }
        if key.starts_with("video_sub_") && !phrase.contains("субтитр") {
            return None;
        }
        if matches!(key, "video_next" | "video_prev") && !phrase.contains("сери") {
            return None;
        }
    }
    let mut command = template.replace("{}", &part);
    if key.starts_with("video_seek_") {
        command = command.replace("перемотай", "перемотай фильм")
    }
    if matches!(key, "sound_down" | "sound_up") && matched.contains(&"music") {
        command = command.replace("сделай", "сделай музыку")
    }
    if command == phrase {
        return None;
    }
    // Automatically route only fully grounded, non-device additions.
    // Power, cleaning, playback and scenarios always require a read-back.
    let direct=matches!(key,"todo_add"|"note_add"|"shop_add"|"timer_start")
        && !re(UNCERTAIN) && re(REQUEST)
        && INTENT.iter().any(|(k,e)|*k==key && e.is_match(phrase))
        && phrase.strip_suffix(&part).is_some_and(|before|Regex::new(r"\b(?:дел[оа]?|задач[уи]?|покуп(?:ки|ок)|магазин|список|блокнот[е]?|заметк[уие]|запис[ьи]|таймер на) $").unwrap().is_match(before));
    Some(Proposal {
        command,
        action: !is_read,
        voice_only: matches!(key, "music_current" | "clock_time" | "clock_date"),
        confirm: !is_read && !direct,
    })
}
fn endpoint(cfg: &Value) -> Option<url::Url> {
    if cfg["semantic_commands"] != true || s(&cfg["plan_model"]).trim().is_empty() {
        return None;
    }
    let base = s(&cfg["plan_base_url"]).trim_end_matches('/');
    let url = url::Url::parse(&format!("{base}/chat/completions")).ok()?;
    (url.scheme() == "http"
        && matches!(url.host_str(), Some("127.0.0.1" | "[::1]"))
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none())
    .then_some(url)
}
pub async fn propose(app: &App, owner: &str, text: &str) -> Option<Proposal> {
    let cfg = &app.cfg["llm"];
    let url = endpoint(cfg)?;
    if domains(text).is_empty() {
        return None;
    }
    let id = owner.to_owned();
    if !app
        .db
        .run(move |db| {
            Ok(db::setting(db, &id, "private")? != true
                && !db.query_row(
                    "SELECT EXISTS(SELECT 1 FROM jobs WHERE device=? AND status='ringing')",
                    [id],
                    |r| r.get::<_, bool>(0),
                )?)
        })
        .await
        .ok()?
    {
        return None;
    }
    let body = json!({"model":cfg["plan_model"],"temperature":0,"stream":false,"max_tokens":112,
        "messages":[{"role":"system","content":prompt::COMMAND},{"role":"user","content":text}],
        "response_format":{"type":"json_object"}});
    let mut res = app
        .web
        .post(url)
        .json(&body)
        .timeout(Duration::from_secs_f64(
            cfg["plan_timeout_s"]
                .as_f64()
                .unwrap_or(10.)
                .clamp(0.2, 20.),
        ))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut buf = vec![];
    while let Some(chunk) = res.chunk().await.ok()? {
        if buf.len() + chunk.len() > 65536 {
            return None;
        }
        buf.extend_from_slice(&chunk);
    }
    let v: Value = serde_json::from_slice(&buf).ok()?;
    let choice: Value =
        serde_json::from_str(v["choices"][0]["message"]["content"].as_str()?).ok()?;
    validate(text, &choice)
}

#[test]
fn intent_requires_local_url_and_grounded_arguments() {
    let mut cfg = json!({"semantic_commands":true,"plan_model":"test","plan_base_url":"http://127.0.0.1:19137/v1"});
    assert!(endpoint(&cfg).is_some());
    for addr in [
        "http://192.168.1.2",
        "http://127.0.0.1@outside.example",
        "http://localhost",
        "https://example.com",
    ] {
        cfg["plan_base_url"] = json!(addr);
        assert!(endpoint(&cfg).is_none());
    }
    let robot = json!({"action":"robot_clean","arg":"кухню"});
    for phrase in [
        "Не надо пылесосить кухню",
        "убери кухню или спальню",
        "попроси робота убрать спальню",
        "попроси робота убрать кухню и спальню",
        "Что такое пылесос?",
        "добрый день",
    ] {
        assert!(validate(phrase, &robot).is_none(), "{phrase}");
    }
    let p = validate("попроси робота убрать кухню", &robot).unwrap();
    assert!(p.confirm && p.action);
    assert_eq!(p.command, "пропылесось кухню");
    assert!(
        validate(
            "Ты можешь записать в покупки хлеб?",
            &json!({"action":"shop_add","arg":"хлеб","url":"x"})
        )
        .is_none()
    );
    assert!(
        validate(
            "поставь таймер на 10 минут",
            &json!({"action":"timer_start","arg":"1 минут"})
        )
        .is_none()
    );
    assert!(
        validate(
            "разбуди меня завтра в 7",
            &json!({"action":"alarm_start","arg":"7"})
        )
        .is_none()
    );
    assert!(
        validate(
            "что из покупок осталось",
            &json!({"action":"shop_list","arg":""})
        )
        .is_some()
    );
    assert!(
        validate(
            "занеси в покупки хлеб",
            &json!({"action":"shop_add","arg":"хлеб"})
        )
        .is_some_and(|p| !p.confirm)
    );
    for line in prompt::COMMAND.lines().skip(1) {
        let key = line.split_once('=').unwrap().0;
        assert!(READ.contains(&key) || INTENT.iter().any(|(k, _)| *k == key));
    }
}
