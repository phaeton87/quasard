//! Parse requests into explicit decisions. No network, no implicit default room.
use pyo3::{exceptions::PyValueError, prelude::*};
use regex::{Regex, RegexSet};
use std::{collections::HashMap, sync::LazyLock};

macro_rules! pattern {
    ($name:ident,$expr:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($expr).unwrap());
    };
}
pattern!(
    LOTOK,
    r"^(?:(?:убери|почисти|очисти) лоток|(?:запусти|начни) (?:уборку|очистку) лотка)(?: пожалуйста)?$"
);
pattern!(FILLERS, r"^(?:(?:а|но|ну|теперь|еще|давай|потом) )+");
pattern!(
    REQUEST,
    r"^(?:помой|мой|вымой|помыть|убери|прибери|пропылесос\w*|отправь|пошли|запусти|останови|приостанови|верни)"
);
pattern!(FAVORITE, r"^мой (?:самый )?любимый\b");
pattern!(
    ROBOT,
    r"^(?:отправь|пошли|запусти) (?:робот )?(?:пылесоса?|его)(?: (.*))?$"
);
pattern!(
    MEDIA,
    r"\b(?:песню|песни|трек|альбом|плейлист|лайк|субтитры|избранного|избранное|озвучку|звук)\b"
);
pattern!(
    DRY,
    r"^(?:убери|уберись|убирай|прибери|приберись|пропылесось|пропылесоси|пропылесосить|начни уборку|запусти уборку|сделай уборку)(?: (.*))?$"
);
pattern!(WET, r"^(?:помой|вымой|мой|помыть|вымыть)(?: (.*))?$");
pattern!(
    CORRECTION,
    r"^(?:не (\w+) а |(\w+) (?:ой )?(?:нет |хотя )(?:лучше )?(?:не (\w+) а )?)(\w+)$"
);
pattern!(PUNCT, r"[^\w\s]");
pattern!(NON_MUSIC, r"[^а-яa-z0-9\s]+");

#[pyclass(frozen, module = "kolonka_native")]
pub struct Commands {
    commands: Vec<(String, Regex)>,
    index: RegexSet,
}
#[pymethods]
impl Commands {
    #[new]
    fn new(source: Vec<(String, String)>) -> PyResult<Self> {
        let error = |e: regex::Error| PyValueError::new_err(e.to_string());
        let mut commands = vec![];
        for (name, re) in source {
            commands.push((name, Regex::new(&format!("^(?:{re})$")).map_err(error)?));
        }
        let index = RegexSet::new(commands.iter().map(|(_, re)| re.as_str())).map_err(error)?;
        Ok(Self { commands, index })
    }
    fn lookup(&self, text: &str) -> Option<(String, String)> {
        let i = self.index.matches(text).iter().next()?;
        let (name, re) = &self.commands[i];
        let captures = re.captures(text)?;
        Some((
            name.clone(),
            captures.get(1).map_or("", |m| m.as_str()).into(),
        ))
    }
}

fn normalize(input: &str) -> String {
    let lower = input.to_lowercase().replace('ё', "е");
    let compact = PUNCT
        .replace_all(&lower, " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    compact
        .strip_prefix("алиса ")
        .unwrap_or(&compact)
        .to_owned()
}

#[pyfunction]
pub fn lotok(text: &str) -> bool {
    LOTOK.is_match(&normalize(text))
}

#[pyclass(frozen, module = "kolonka_native")]
pub struct Vacuum {
    rooms: HashMap<String, String>,
    controls: Commands,
}
type Cleaning = (Option<String>, &'static str, String, bool);
#[pymethods]
impl Vacuum {
    #[new]
    fn new(rooms: HashMap<String, String>, controls: Vec<(String, String)>) -> PyResult<Self> {
        Ok(Self {
            rooms,
            controls: Commands::new(controls)?,
        })
    }

    fn resolve(&self, input: &str) -> Option<Cleaning> {
        let norm = normalize(input);
        let mut text = norm.strip_prefix("пожалуйста ").unwrap_or(&norm);
        if let Some(m) = FILLERS.find(text)
            && REQUEST.is_match(&text[m.end()..])
        {
            text = &text[m.end()..];
        }
        if FAVORITE.is_match(text) || text.contains("лоток") || text.contains("лотка") {
            return None;
        }
        if let Some((action, _)) = self
            .controls
            .lookup(text.strip_suffix(" пожалуйста").unwrap_or(text))
        {
            return Some((None, "vacuum", action, false));
        }
        let (rest, mop) = if let Some(m) = ROBOT.captures(text) {
            let tail = m.get(1).map_or("", |m| m.as_str());
            (
                tail,
                tail.split_whitespace()
                    .any(|w| matches!(w, "мыть" | "помыть" | "вымыть")),
            )
        } else {
            if MEDIA.is_match(text) {
                return None;
            }
            let (m, wet) = if let Some(m) = DRY.captures(text) {
                (m, false)
            } else {
                (WET.captures(text)?, true)
            };
            (m.get(1).map_or("", |m| m.as_str()), wet)
        };
        let filler = |w: &str| {
            matches!(
                w,
                "мыть"
                    | "помыть"
                    | "вымыть"
                    | "пропылесосить"
                    | "убирать"
                    | "убраться"
                    | "пол"
                    | "полы"
                    | "пожалуйста"
            )
        };
        let omitted = rest.split_whitespace().all(filler) || matches!(rest, "там" | "там же");
        let dest = rest
            .split_whitespace()
            .filter(|w| !filler(w) && !matches!(*w, "в" | "на" | "комнату"))
            .collect::<Vec<_>>()
            .join(" ");
        let mut room = self.rooms.get(&dest).cloned();
        if room.is_none()
            && let Some(c) = CORRECTION.captures(&dest)
        {
            let old = c
                .get(1)
                .or_else(|| c.get(2))
                .and_then(|v| self.rooms.get(v.as_str()));
            if old.is_some() && c.get(3).is_none_or(|m| self.rooms.get(m.as_str()) == old) {
                room = self.rooms.get(&c[4]).cloned();
            }
        }
        if matches!(
            dest.as_str(),
            "везде"
                | "все"
                | "всю квартиру"
                | "все комнаты"
                | "во всей квартире"
                | "во всех комнатах"
        ) || matches!(text, "уберись" | "уберись пожалуйста")
        {
            room = Some("все".into());
        }
        let reuse = room.is_none() && omitted;
        Some((
            room,
            if mop { "mop" } else { "vacuum" },
            "clean".into(),
            reuse,
        ))
    }
}

#[pyfunction]
pub fn music_score(query: &str, name: &str) -> u8 {
    let normalize = |s: &str| {
        NON_MUSIC
            .replace_all(&s.to_lowercase().replace('ё', "е"), " ")
            .trim()
            .to_string()
    };
    let q = normalize(query);
    let n = normalize(name);
    if q.is_empty() || n.is_empty() {
        0
    } else if q == n {
        100
    } else if n.starts_with(&q) {
        80
    } else if n.contains(&q) {
        60
    } else if q.split_whitespace().all(|w| n.contains(w)) {
        20
    } else {
        0
    }
}

#[pyfunction]
pub fn title_stems(title: &str) -> Vec<String> {
    let mut words = title.split_whitespace().collect::<Vec<_>>();
    let mut stems = Vec::new();
    for i in 0..words.len() {
        let word = words[i];
        for suffix in ["ой", "ей", "а", "я", "у", "ю", "ы", "и"] {
            if let Some(stem) = word.strip_suffix(suffix)
                && stem.chars().count() >= 3
            {
                words[i] = stem;
                let candidate = words.join(" ");
                if candidate != title && !stems.contains(&candidate) {
                    stems.push(candidate);
                }
                words[i] = word;
                break;
            }
        }
    }
    stems
}

/// Normalize a requested end state only after the dialogue layer has rejected
/// negations, combined commands and ambiguous requests.
#[pyfunction]
pub fn result_phrase(kind: &str, matched: &Bound<'_, PyAny>) -> PyResult<String> {
    let part = |index: usize| matched.get_item(index)?.extract::<String>();
    Ok(match kind {
        "tv" => {
            let verb = if part(2)? == "выключился" {
                "выключи"
            } else {
                "включи"
            };
            format!("{verb} {}", part(1)?)
        }
        "dock" => "отправь пылесос на базу".into(),
        "clean" => {
            let verb = if part(1)? == "помыл" {
                "помой"
            } else {
                "убери"
            };
            format!("{verb} {}", part(2)?)
        }
        "lotok" => "очисти лоток".into(),
        "play" => "включи музыку".into(),
        "stop" => "останови музыку".into(),
        _ => return Err(PyValueError::new_err("unknown requested state")),
    })
}

#[pyfunction]
pub fn focus_deadline(clock: &Bound<'_, PyAny>, ttl: f64) -> PyResult<f64> {
    Ok(clock.call_method0("monotonic")?.extract::<f64>()? + ttl)
}
