//! Music transport and library requests. An explicit song prefix disambiguates
//! titles that would otherwise refer to an appliance or a timer.
use pyo3::{exceptions::PyValueError, prelude::*};
use regex::{Regex, RegexSet};
use std::{collections::HashSet, sync::LazyLock};

static FILM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(фильм\w*|сериал\w*|телевизор\w*|кино)\b").unwrap());
static MUSIC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(песн\w*|трек\w*|саундтрек\w*|музык\w*)\b").unwrap());
static RATING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(нравится|понравилось|нравятся)\b").unwrap());
static NEG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bне (нравится|понравилось|нравятся)\b").unwrap());
static PLEASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|\s)пожалуйста(?:\s|$)").unwrap());

fn rating(text: &str, question: bool) -> Option<&'static str> {
    let mut words = text.split_whitespace();
    if question
        || matches!(
            words.next()?,
            "что" | "кто" | "почему" | "как" | "какая" | "какой" | "какие"
        )
        || text.split_whitespace().count() > 6
        || text.split_whitespace().any(|w| w == "тебе")
        || (FILM.is_match(text) && !MUSIC.is_match(text))
    {
        return None;
    }
    if NEG.is_match(text) {
        Some("dislike")
    } else if RATING.is_match(text) {
        Some("like")
    } else {
        None
    }
}

#[pyclass(frozen, module = "kolonka_native")]
pub struct MusicRules {
    actions: Vec<String>,
    exact: RegexSet,
    patterns: Vec<Regex>,
    modifiers: HashSet<String>,
    blocked: RegexSet,
    volume: Regex,
}

#[pymethods]
impl MusicRules {
    #[new]
    fn new(
        rules: Vec<(String, String)>,
        modifiers: Vec<String>,
        blocked: Vec<String>,
        volume: &str,
    ) -> PyResult<Self> {
        let bad = |err: regex::Error| PyValueError::new_err(err.to_string());
        let (actions, exprs): (Vec<_>, Vec<_>) = rules.into_iter().unzip();
        let patterns: Vec<_> = exprs
            .iter()
            .map(|p| Regex::new(&format!("^(?:{p})$")))
            .collect::<Result<_, _>>()
            .map_err(bad)?;
        Ok(Self {
            actions,
            exact: RegexSet::new(patterns.iter().map(Regex::as_str)).map_err(bad)?,
            patterns,
            modifiers: modifiers.into_iter().collect(),
            blocked: RegexSet::new(blocked.iter().map(|p| format!("^(?:{p})$"))).map_err(bad)?,
            volume: Regex::new(&format!("^(?:{volume})")).map_err(bad)?,
        })
    }

    fn resolve<'a>(&'a self, text: &str, question: bool) -> Option<(&'a str, String)> {
        let found = self.exact.matches(text).iter().next();
        let action = found.map_or("", |i| self.actions[i].as_str());
        if !matches!(action, "remaining" | "position" | "dislike")
            && let Some(a) = rating(text, question)
        {
            return Some((a, String::new()));
        }
        let re = self.patterns.get(found?)?;
        match action {
            "enqueue_suffix" => {
                let caps = re.captures(text)?;
                Some((
                    "enqueue",
                    PLEASE
                        .replace_all(caps.get(1)?.as_str(), " ")
                        .trim()
                        .to_owned(),
                ))
            }
            "enqueue_prefix" => {
                Some(("enqueue", query(re.captures(text)?.get(1)?.as_str()).into()))
            }
            "search" => {
                if self.volume.is_match(text) {
                    return None;
                }
                let caps = re.captures(text)?;
                let mut q = query(caps.get(4)?.as_str());
                if caps.get(3).is_none() {
                    if q == "погромче" || q == "потише" {
                        return None;
                    }
                    q = q
                        .strip_prefix("погромче ")
                        .or_else(|| q.strip_prefix("потише "))
                        .unwrap_or(q);
                    let mut guard = q;
                    for _ in 0..2 {
                        let (word, rest) = guard.split_once(' ').unwrap_or((guard, ""));
                        if !self.modifiers.contains(word) {
                            break;
                        }
                        guard = rest;
                    }
                    if self.blocked.is_match(guard) {
                        return None;
                    }
                }
                if q.is_empty() || (q.starts_with("на паузу") && q.contains("таймер"))
                {
                    return None;
                }
                Some(("search", q.into()))
            }
            _ => Some((action, String::new())),
        }
    }
}

fn query(text: &str) -> &str {
    text.strip_suffix(" пожалуйста").unwrap_or(text).trim()
}

#[test]
fn rating_excludes_questions_and_video() {
    assert_eq!(rating("мне не нравится", false), Some("dislike"));
    assert_eq!(rating("мне нравится фильм", false), None);
    assert_eq!(rating("мне нравится саундтрек фильма", false), Some("like"));
    assert_eq!(rating("тебе нравится песня", false), None);
    assert_eq!(rating("мне нравится песня", true), None);
}
