//! TorrMon voice protocol over the local TV adapter socket.
use super::*;
use regex::Regex;
use std::{sync::LazyLock, time::Instant};
const PARTICLES: &str = r"(?:скачай|загрузи|докачай|включи|поставь|покажи|найди|выключи|убери|отправь|проверь|поменяй|верни|напомни|спроси|расскажи|подскажи|скажи|что|как|какие|какой|какая|какое|кто|где|когда|почему|сколько|чего)";
const ROUTES: &[(&str, &str, bool)] = &[
    (
        "stuck",
        r#"что (?:у меня )?(?:зависло|застряло)(?: в загрузках)?"#,
        true,
    ),
    (
        "download-reason",
        r#"почему не скачивается (?:сериал |фильм )?(.{1,90})"#,
        true,
    ),
    (
        "retry-downloads",
        r#"повтори (?:все )?(?:неудачные|зависшие) загрузки"#,
        true,
    ),
    ("replacement", r#"(?:найди|поищи) другую раздачу"#, true),
    (
        "downloaded-today",
        r#"что (?:нового )?скачалось сегодня"#,
        true,
    ),
    (
        "watched-size",
        r#"сколько места занимают просмотренные фильмы"#,
        true,
    ),
    (
        "weekend",
        r#"(?:покажи,? )?что можно досмотреть за выходные"#,
        true,
    ),
    ("studio-date", r#"когда появится следующая серия"#, true),
    (
        "download-next-same",
        r#"(?:скачай|загрузи) следующую серию в той же озвучке"#,
        true,
    ),
    (
        "hide-resume",
        r#"убери (?:этот сериал|этот фильм|это) из продолжения просмотра"#,
        true,
    ),
    (
        "next-unseen",
        r#"(?:включи|поставь) (?:мне )?следующую (?:непросмотренную|не просмотренную) серию"#,
        true,
    ),
    (
        "refill-three",
        r#"(?:скачай|загрузи|докачай) (?:мне )?(?:три|3) серии вперед"#,
        true,
    ),
    (
        "finishable",
        r#"какие сериалы (?:уже )?можно досмотреть (?:полностью|до конца)"#,
        true,
    ),
    (
        "wait-audio",
        r#"сколько (?:еще )?осталось ждать (?:озвучку )?([а-яa-z0-9 .-]{1,45})"#,
        true,
    ),
    (
        "why-pending",
        r#"почему эта серия (?:еще )?не скачалась"#,
        true,
    ),
    (
        "season-size",
        r#"сколько места (?:займет|занимает) (?:весь|этот) сезон"#,
        true,
    ),
    (
        "ad-free",
        r#"(?:покажи|найди) (?:только )?(?:версии|раздачи|озвучки) без рекламы"#,
        true,
    ),
    (
        "audio-back",
        r#"(?:верни|включи) (?:мне )?(?:предыдущую|прошлую) озвучку"#,
        true,
    ),
    (
        "yesterday",
        r#"что я (?:смотрел[а]? вчера|вчера смотрел[а]?)"#,
        true,
    ),
    (
        "stop-auto",
        r#"(?:больше не скачивай|не скачивай больше) этот сериал автоматически"#,
        true,
    ),
    (
        "episode-audio",
        r#"какие (?:еще )?озвучки (?:есть|доступны) (?:у|для) этой серии"#,
        false,
    ),
    (
        "play-audio",
        r#"(?:включи|поставь) эту серию (?:в (?:озвучке )?|с озвучкой )([а-яa-z0-9 .-]{1,45})"#,
        false,
    ),
    (
        "episodes-in",
        r#"какие серии (?:уже )?(?:есть|доступны) (?:в (?:озвучке )?|с озвучкой )([а-яa-z0-9 .-]{1,45})"#,
        false,
    ),
    (
        "repair-season",
        r#"(?:скачай|загрузи) (?:мне )?(?:недостающие|пропущенные) серии этого сезона"#,
        false,
    ),
    (
        "fallback-audio",
        r#"если до завтра не будет (?:озвучки )?([а-яa-z0-9 .-]{1,45}?),? (?:то )?(?:скачай|загрузи) (?:в озвучке )?([а-яa-z0-9 .-]{1,45})"#,
        false,
    ),
    ("waiting", r#"какие сериалы я (?:сейчас )?жду"#, false),
    (
        "since-view",
        r#"что (?:нового )?появилось (?:с|после) (?:моего )?последнего просмотра"#,
        false,
    ),
    (
        "why-release",
        r#"почему (?:была )?выбрана (?:именно )?эта раздача"#,
        false,
    ),
    (
        "next-same",
        r#"(?:включи|поставь) следующую серию (?:с той же озвучкой|в той же озвучке)"#,
        false,
    ),
    (
        "ignore-audio",
        r#"(?:больше не предлагай|не предлагай больше) эту озвучку для этого сериала"#,
        false,
    ),
    (
        "ready-today",
        r#"что (?:у меня )?(?:сегодня вышло|вышло сегодня)(?: из моих сериалов)?,? и (?:уже )?можно (?:уже )?(?:смотреть|посмотреть)"#,
        false,
    ),
    (
        "unfinished",
        r#"какие сериалы я (?:начал[аи]?|смотрел[аи]?),? (?:и|но) (?:еще )?не досмотрел[аи]?"#,
        false,
    ),
    (
        "missing",
        r#"(?:почему нет|где) следующ(?:ей серии|ая серия)(?: (?:сериала )?(.{1,100}))?"#,
        false,
    ),
    (
        "other-audio",
        r#"(?:найди|поищи) (?:этот сериал|сериал (.{1,100})) в другой озвучке"#,
        false,
    ),
    (
        "other-audio",
        r#"какие (?:еще )?озвучки (?:есть|доступны)(?: (?:у|для) (?:сериала )?(.{1,100}))?"#,
        false,
    ),
    (
        "later-series",
        r#"напомни (?:мне )?(вечером|сегодня вечером|завтра|на выходных) посмотреть последнюю серию(?: (?:сериала )?(.{1,100}))?"#,
        false,
    ),
    (
        "fits",
        r#"что (?:я могу|можно) посмотреть за (полчаса|пол часа|час|[а-я0-9 ]{1,30} минут(?:у|ы)?)"#,
        false,
    ),
    (
        "episode-wait",
        r#"(?:скачай|загрузи) (?:мне )?([а-я0-9 ]{1,30}?) серию ([а-я0-9 ]{1,30}?) сезона(?: (?:сериала )?(.{1,80}?))?(?: в озвучке ([а-яa-z0-9 .-]{1,32}))?,? и (?:сообщи|скажи|уведоми),? когда (?:она )?(?:будет готова|можно (?:будет )?смотреть)"#,
        false,
    ),
    (
        "next-after",
        r#"(?:включи|поставь) следующую серию,? и выключи (?:телевизор|тв) после (?:нее|серии|просмотра)"#,
        false,
    ),
    (
        "movie-wait",
        r#"(?:скачай|загрузи) (?:мне )?фильм(?: (.{1,105}?))?,? и (?:сообщи|скажи|уведоми),? когда (?:его )?можно (?:будет )?смотреть"#,
        false,
    ),
    (
        "latest",
        r#"(?:скачай|загрузи) (?:мне )?последний сезон (?:сериала )?(.{1,110})"#,
        false,
    ),
    (
        "better",
        r#"(?:найди|поищи) этот фильм в (?:хорошем|лучшем) качестве"#,
        false,
    ),
    (
        "today",
        r#"что (?:(?:нового|новенького) )?(?:(?:сегодня )?вышло(?: сегодня)?) (?:из|в) моих сериал(?:ов|ах)"#,
        false,
    ),
    (
        "last",
        r#"(?:покажи|включи) то,? что (?:только что|недавно) скачалось"#,
        false,
    ),
    (
        "clarify",
        r#"поменяй озвучку на (?:дорожку )?(?:номер )?([а-яa-z0-9 .-]{1,45})"#,
        false,
    ),
    (
        "after",
        r#"выключи (?:телевизор|тв) после (?:этой серии|этого фильма|просмотра)"#,
        false,
    ),
];

const SOCKET: &str = "/run/torrmon-tv/emby.sock";
static PATTERNS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    ROUTES
        .iter()
        .map(|(_, pat, _)| Regex::new(&format!("^(?:{pat})$")).unwrap())
        .collect()
});
static PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:torrmon|торр?мон\w*)\s*[,:!\-]?\s*").unwrap());
static PARTICLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"\b({PARTICLES})\s+же\b\s*")).unwrap());
static PLEASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*[,;]?\s*пожалуйста\b[,;]?\s*").unwrap());
static CHOOSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:(скачай|загрузи|включи|выбери) )?(?:(?:номер|вариант) )?([а-я0-9 ]{1,30}?)(?: из (?:них|названных))?(?: версию| озвучку| вариант)?$").unwrap()
});
#[derive(Default)]
pub struct Offers(Mutex<HashMap<String, Offer>>);
struct Offer {
    at: Instant,
    mode: String,
    ticket: String,
}
type Intent = (&'static str, String);
fn title(t: &str) -> &str {
    match t.trim_matches([' ', '«', '»']) {
        "клиники" => "Клиника",
        v => v,
    }
}
fn number(n: &str) -> Option<i64> {
    let v = local::digits(n);
    if let Ok(x) = v.parse::<i64>()
        && x > 0
    {
        return Some(x);
    }
    let roots = [
        "перв",
        "втор",
        "трет",
        "четверт",
        "пят",
        "шест",
        "седьм",
        "восьм",
        "девят",
        "десят",
        "одиннадцат",
        "двенадцат",
    ];
    roots
        .iter()
        .position(|w| {
            n.strip_prefix(*w).is_some_and(|tail| {
                matches!(
                    tail,
                    "ую" | "ый"
                        | "ой"
                        | "ого"
                        | "ая"
                        | "юю"
                        | "ий"
                        | "яя"
                        | "ьего"
                        | "ей"
                        | "ью"
                        | "ья"
                )
            })
        })
        .map(|i| i as i64 + 1)
}
fn parse(t: &str) -> Option<Intent> {
    let t = t.replace("-ка ", " ");
    let t = PLEASE.replace_all(&t, " ");
    let clean = PARTICLE.replace_all(&t, "$1 ");
    let text = PREFIX.replace(&clean, "");
    let text = text.trim();
    if PREFIX.is_match(&clean)
        && matches!(
            text,
            "что нового" | "что новенького" | "что нового появилось" | "что нового вышло"
        )
    {
        return Some(("since-view", String::new()));
    }
    for ((intent, _, _), re) in ROUTES.iter().zip(PATTERNS.iter()) {
        let Some(m) = re.captures(text) else { continue };
        let a = |i| m.get(i).map_or("", |v| v.as_str().trim());
        let term = match *intent {
            "fallback-audio" => json!([a(1), a(2)]).to_string(),
            "latest" | "other-audio" | "missing" | "movie-wait" => title(a(1)).into(),
            "later-series" => format!(
                "{}:{}",
                match a(1) {
                    "завтра" => "tomorrow",
                    "на выходных" => "weekend",
                    _ => "evening",
                },
                title(a(2))
            ),
            "fits" => {
                let minutes = match a(1) {
                    "полчаса" | "пол часа" => 30,
                    "час" => 60,
                    v => number(v.rsplit_once(' ')?.0)?,
                };
                if minutes > 360 {
                    return None;
                }
                minutes.to_string()
            }
            "episode-wait" => {
                let (Some(episode), Some(season)) = (number(a(1)), number(a(2))) else {
                    return Some((
                        "clarify",
                        "Уточните один номер сезона и одну серию. Подписку не создала.".into(),
                    ));
                };
                let (series, voice) = a(3)
                    .strip_prefix("в озвучке ")
                    .map_or((a(3), a(4)), |voice| ("", voice));
                let studio = match voice {
                    "лостфильм" | "лостфилм" => "LostFilm",
                    "ти ви шоус" | "тивишоус" => "TVShows",
                    "резка" => "HDRezka",
                    "кубик в кубе" => "Кубик в Кубе",
                    "ред хед саунд" => "Red Head Sound",
                    v => v,
                };
                json!([season, episode, title(series), studio]).to_string()
            }
            "clarify" => {
                let name = a(1).trim_end_matches(" дорожку");
                if name.contains(" или ") || name.contains(" и ") {
                    return Some(("clarify", "Уточните один номер дорожки.".into()));
                }
                return Some((
                    "audio",
                    number(name).map_or_else(|| name.to_owned(), |n| n.to_string()),
                ));
            }
            _ => a(1).to_owned(),
        };
        return (term.chars().count() <= 150).then_some((*intent, term));
    }
    None
}
fn follow(offer: Offer, text: &str) -> Option<Intent> {
    let elapsed = offer.at.elapsed().as_secs();
    if offer.mode == "subject" && elapsed < 300 {
        return match text {
            "сколько серий"
            | "сколько там серий"
            | "а сколько серий"
            | "сколько в нем серий"
            | "сколько в этом сезоне серий" => Some(("count", offer.ticket)),
            "включи первую серию" | "включи первую" | "поставь первую серию" => {
                Some(("first", offer.ticket))
            }
            _ => None,
        };
    }
    if elapsed >= 90 {
        return None;
    }
    if matches!(
        text,
        "нет" | "отмена" | "отмени" | "не надо" | "не скачивай" | "не включай"
    ) {
        return Some(("clarify", "Хорошо, ничего не меняю.".into()));
    }
    let (act, n) = match offer.mode.as_str() {
        "confirm"
            if matches!(
                text,
                "да" | "подтверждаю" | "да подтверждаю" | "да, подтверждаю" | "подтверди"
            ) =>
        {
            ("confirm", 0)
        }
        "choose" => {
            let m = CHOOSE.captures(text)?;
            let n = match &m[2] {
                "последнюю" | "последний" => -1,
                v => number(v)?,
            };
            let act = match m.get(1).map_or("", |v| v.as_str()) {
                "скачай" | "загрузи" => "download",
                "включи" => "play",
                _ => "choose",
            };
            (act, n)
        }
        _ => return None,
    };
    Some(("voice-reply", json!([offer.ticket, act, n]).to_string()))
}
async fn request(socket: &str, intent: &str, term: &str) -> Result<Value> {
    let web = reqwest::Client::builder()
        .no_proxy()
        .unix_socket(socket.to_owned())
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(56))
        .build()?;
    let prefer = matches!(intent, "other-audio" | "episode-audio" | "voice-reply")
        || ROUTES.iter().any(|(k, _, v)| *v && *k == intent);
    for v35 in [prefer, false] {
        let body = if v35 {
            json!({"intent":"voice35","term":json!([intent,term]).to_string()})
        } else {
            json!({"intent":intent,"term":term})
        };
        let mut res = web
            .post("http://localhost/TV/Voice")
            .json(&body)
            .send()
            .await?
            .error_for_status()?;
        let mut data = vec![];
        while let Some(chunk) = res.chunk().await? {
            ensure!(
                data.len() + chunk.len() <= 1024 * 1024,
                "TV reply too large"
            );
            data.extend_from_slice(&chunk);
        }
        let mut msg: Value = serde_json::from_slice(&data)?;
        let msg = msg["message"].take();
        if v35 && msg == "Неизвестная команда" && matches!(intent, "other-audio" | "episode-audio")
        {
            continue;
        }
        ensure!(msg.is_string() || msg["message"].is_string(), "no message");
        return Ok(msg);
    }
    anyhow::bail!("TV service unavailable")
}
pub async fn route(app: &App, key: &str, t: &str) -> Option<String> {
    let prev = {
        let mut offers = app.offers.0.lock().unwrap();
        offers.retain(|_, o| o.at.elapsed().as_secs() < 300);
        offers.remove(key)
    };
    if matches!(
        t,
        "что ты умеешь в торрмон" | "что ты умеешь в torrmon" | "что умеет торрмон"
    ) {
        return Some("TorrMon ищет серии и озвучки. Спроси, что вышло сегодня или какие сериалы можно досмотреть.".into());
    }
    let (action, term) = parse(t).or_else(|| follow(prev?, t))?;
    if action == "clarify" {
        return Some(term);
    }
    let Ok(msg) = request(SOCKET, action, &term).await else {
        return Some("Нет ответа от TorrMon. Проверьте подключение в настройках.".into());
    };
    let text = msg.as_str().unwrap_or_else(|| s(&msg["message"]));
    let pending =
        if matches!(s(&msg["mode"]), "confirm" | "choose") && !s(&msg["ticket"]).is_empty() {
            Some((s(&msg["mode"]), s(&msg["ticket"])))
        } else if action == "latest"
            && [
                "Добавлен сериал",
                "Этот сезон уже добавлен",
                "Уже добавлено",
            ]
            .iter()
            .any(|p| text.starts_with(p))
        {
            Some(("subject", term.as_str()))
        } else {
            None
        };
    if let Some((mode, ticket)) = pending {
        app.offers.0.lock().unwrap().insert(
            key.to_owned(),
            Offer {
                at: Instant::now(),
                ticket: ticket.into(),
                mode: mode.into(),
            },
        );
    }
    Some(text.to_owned())
}
#[test]
fn voice_rules() {
    assert_eq!(
        parse("торрмон, что нового"),
        Some(("since-view", String::new()))
    );
    assert_eq!(
        parse("какие озвучки есть у этой серии").unwrap().0,
        "episode-audio"
    );
    assert_eq!(parse("скачай последнюю песню"), None);
    let (action,data)=parse("скачай третью серию второго сезона клиники в озвучке лостфильм и сообщи, когда будет готова").unwrap();
    assert_eq!(action, "episode-wait");
    assert_eq!(
        serde_json::from_str::<Value>(&data).unwrap(),
        json!([2, 3, "Клиника", "LostFilm"])
    );
    let ask = || Offer {
        ticket: "abc".into(),
        at: Instant::now(),
        mode: "choose".into(),
    };
    assert!(follow(ask(), "да").is_none());
    assert_eq!(
        follow(ask(), "включи вторую").unwrap().1,
        json!(["abc", "play", 2]).to_string()
    );
}
