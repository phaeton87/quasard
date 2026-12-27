//! Resolve stream numbers against the currently playing source alone.
use super::*;
#[derive(Debug, PartialEq)]
enum Select {
    List,
    Language(&'static str),
    Index(usize),
    Off,
}
#[derive(Debug, PartialEq)]
pub struct Choice {
    kind: &'static str,
    select: Select,
}
pub fn parse(text: &str) -> Option<Choice> {
    let (kind, select) = match text {
        "какие есть субтитры" | "список субтитров" | "какие субтитры доступны" => {
            ("Subtitle", Select::List)
        }
        "какие есть озвучки"
        | "какие озвучки доступны"
        | "какие есть звуковые дорожки"
        | "список озвучек" => ("Audio", Select::List),
        "включи субтитры" | "покажи субтитры" => {
            ("Subtitle", Select::Language(""))
        }
        "включи русские субтитры" | "субтитры на русском" => {
            ("Subtitle", Select::Language("rus"))
        }
        "включи английские субтитры" | "субтитры на английском" => {
            ("Subtitle", Select::Language("eng"))
        }
        "выключи субтитры" | "отключи субтитры" | "убери субтитры" => {
            ("Subtitle", Select::Off)
        }
        "включи русскую озвучку" | "озвучка на русском" => {
            ("Audio", Select::Language("rus"))
        }
        "включи английскую озвучку" | "озвучка на английском" => {
            ("Audio", Select::Language("eng"))
        }
        _ => {
            let digits = local::digits(text);
            let (prefix, n) = digits.rsplit_once(' ')?;
            let kind = match prefix.trim_end_matches(" номер") {
                "включи субтитры" | "субтитры" | "дорожка субтитров" => {
                    "Subtitle"
                }
                "включи озвучку" | "озвучка" | "включи звуковую дорожку" | "звуковая дорожка" => {
                    "Audio"
                }
                _ => return None,
            };
            (
                kind,
                Select::Index(n.parse::<usize>().ok()?.checked_sub(1)?),
            )
        }
    };
    Some(Choice { kind, select })
}
fn streams<'a>(state: &'a Value, item: &'a Value, kind: &str) -> Vec<&'a Value> {
    let id = s(&state["MediaSourceId"]);
    let source = &state["MediaSource"];
    let mut list = if source["MediaStreams"]
        .as_array()
        .is_some_and(|v| !v.is_empty())
        && (id.is_empty() || source["Id"].is_null() || source["Id"] == id)
    {
        &source["MediaStreams"]
    } else if !id.is_empty()
        && let Some(sources) = item["MediaSources"].as_array()
        && !sources.is_empty()
    {
        let Some(chosen) = sources.iter().find(|v| v["Id"] == id) else {
            return vec![];
        };
        &chosen["MediaStreams"]
    } else {
        &item["MediaStreams"]
    }
    .as_array()
    .into_iter()
    .flatten()
    .filter(|v| v["Type"] == kind && v["Index"].as_i64().is_some_and(|i| i >= 0))
    .collect::<Vec<_>>();
    list.sort_by_key(|v| int(&v["Index"]));
    list
}
fn index(streams: &[&Value], select: &Select) -> Option<i64> {
    let stream = match select {
        Select::Off => return Some(-1),
        Select::List => return None,
        Select::Index(n) => streams.get(*n)?,
        Select::Language(lang) => {
            let language = if lang.is_empty() { "rus" } else { *lang };
            streams
                .iter()
                .find(|v| {
                    matches!(
                        (s(&v["Language"]).to_ascii_lowercase().as_str(), language),
                        ("rus" | "ru", "rus") | ("eng" | "en", "eng")
                    )
                })
                .or_else(|| lang.is_empty().then(|| streams.first()).flatten())?
        }
    };
    stream["Index"].as_i64()
}
pub async fn execute(app: &Bridge, cfg: &Value, request: Choice) -> Result<String> {
    let current = session(app, cfg).await?;
    let state = &current["PlayState"];
    let playing = &current["NowPlayingItem"];
    let sid = component(s(&current["Id"]))?;
    let uid = component(s(&cfg["user_id"]))?;
    let media = component(s(&playing["Id"]))?;
    let info = if request.select == Select::Off
        || (s(&state["MediaSourceId"]).is_empty()
            && !streams(state, playing, request.kind).is_empty())
    {
        playing.clone()
    } else {
        emby(
            app,
            GET,
            &format!("/Users/{uid}/Items/{media}"),
            &[("Fields", "MediaStreams,MediaSources")],
            None,
        )
        .await?
    };
    let list = streams(state, &info, request.kind);
    if request.select == Select::List {
        if list.is_empty() {
            return Ok("В этом видео нет доступных дорожек.".into());
        }
        let names = list
            .iter()
            .take(8)
            .enumerate()
            .map(|(n, v)| {
                let label = ["DisplayTitle", "Title", "Language", "Codec"]
                    .iter()
                    .map(|k| s(&v[*k]))
                    .find(|t| !t.is_empty())
                    .unwrap_or("без названия");
                format!("{}. {}", n + 1, workspace::short(label, 90))
            })
            .collect::<Vec<_>>();
        return Ok(names.join(". "));
    }
    let Some(index) = index(&list, &request.select) else {
        return Ok("В этом видео нет нужной дорожки.".into());
    };
    let field = format!("{}StreamIndex", request.kind);
    let command = format!("Set{field}");
    if state[&field] == index {
        return Ok("Уже выбрано.".into());
    }
    if !current["SupportedCommands"]
        .as_array()
        .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(command.as_str())))
    {
        return Ok("Emby на телевизоре не поддерживает эту команду.".into());
    }
    let same = |v: &Value| {
        v["Id"] == sid
            && v["UserId"] == uid
            && v["NowPlayingItem"]["Id"] == media
            && v["PlayState"]["MediaSourceId"] == state["MediaSourceId"]
    };
    ensure!(same(&session(app, cfg).await?), "video changed");
    emby(
        app,
        POST,
        &format!("/Sessions/{sid}/Command"),
        &[],
        Some(&json!({"Name":command,"Arguments":{"Index":index.to_string()}})),
    )
    .await?;
    for _ in 0..8 {
        sleep(Duration::from_millis(350)).await;
        let after = session(app, cfg).await?;
        ensure!(same(&after), "video changed");
        if after["PlayState"][&field] == index {
            return Ok("Готово.".into());
        }
    }
    anyhow::bail!("track change not confirmed")
}
#[test]
fn select_active_source_only() {
    let item = json!({"MediaSources":[{"Id":"a","MediaStreams":[{"Type":"Audio","Index":0,"Language":"ru"}]},
        {"Id":"b","MediaStreams":[{"Type":"Subtitle","Index":4,"Language":"en"},{"Type":"Audio","Index":2,"Language":"ru"},{"Type":"Subtitle","Index":3,"Language":"ru"}]}]});
    let state = json!({"MediaSourceId":"b"});
    let list = streams(&state, &item, "Subtitle");
    assert_eq!(
        index(&list, &parse("включи английские субтитры").unwrap().select),
        Some(4)
    );
    assert_eq!(
        index(&list, &parse("субтитры номер один").unwrap().select),
        Some(3)
    );
    assert_eq!(index(&list, &Select::Index(2)), None);
    assert_eq!(index(&list, &Select::Off), Some(-1));
    assert!(streams(&json!({"MediaSourceId":"x"}), &item, "Audio").is_empty());
    assert!(parse("не включай субтитры").is_none());
}
