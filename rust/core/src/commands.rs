//! Stateless parsing only. Device calls and persistence happen after finalization.
use pyo3::{exceptions::PyValueError, prelude::*};
use regex::{Regex, RegexSet};
use std::{collections::HashMap, sync::LazyLock};

#[pyclass(frozen, module = "kolonka_native")]
pub struct Numbers {
    values: HashMap<String, u64>,
}

#[pymethods]
impl Numbers {
    #[new]
    fn new(values: HashMap<String, u64>) -> Self {
        Self { values }
    }

    fn spoken(&self, text: &str) -> String {
        let mut out = Vec::<String>::new();
        let mut acc = None;
        let mut thousands = 0u64;
        for w in text.split_whitespace().chain(std::iter::once("")) {
            if let Some(n) = self.values.get(w) {
                acc = Some(acc.unwrap_or(0) + n);
            } else if matches!(w, "тысяча" | "тысячи" | "тысяч" | "тысячу") {
                thousands += acc.unwrap_or(1).max(1) * 1000;
                acc = Some(0);
            } else {
                if let Some(n) = acc.take() {
                    out.push((thousands + n).to_string());
                    thousands = 0;
                }
                if !w.is_empty() {
                    out.push(w.to_owned());
                }
            }
        }
        out.join(" ")
    }

    fn single(&self, words: &str) -> Option<u64> {
        let mut total = 0;
        let mut limit = None;
        let mut ambiguous = false;
        for word in words.split_whitespace() {
            let value = match self.values.get(word) {
                Some(v) => *v,
                None if word.len() <= 3 && word.bytes().all(|b| b.is_ascii_digit()) => {
                    word.parse().ok()?
                }
                _ => return Some(0),
            };
            if let Some(n) = limit
                && (value == 0 || value >= n)
            {
                ambiguous = true;
            }
            total += value;
            limit = Some(match word {
                "сто" | "двести" | "триста" | "четыреста" | "пятьсот" | "шестьсот" | "семьсот"
                | "восемьсот" | "девятьсот" => 100,
                "двадцать"
                | "тридцать"
                | "сорок"
                | "пятьдесят"
                | "шестьдесят"
                | "семьдесят"
                | "восемьдесят"
                | "девяносто" => 10,
                _ => 0,
            });
        }
        (!ambiguous).then_some(total)
    }
}

const UNITS: &str = r"(?:дн(?:ей|я|и)?|день|час\w*|минут\w*|мин|секунд\w*|сек)";
static DURATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"([0-9]+(?:[.,][0-9]+)?)\s*({UNITS})\b")).unwrap());
static SINGULAR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:минуту|час|секунду|день)\b").unwrap());
static NEGATIVE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bминус \d|[-−]\s*\d").unwrap());
static INTERVAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"\b(?:через|на)\s+((?:(?:[0-9]+(?:[.,][0-9]+)?\s*)?{UNITS}\b(?:\s+и\s+|\s+)?)+)"
    ))
    .unwrap()
});

/// Input has already passed the conversation-specific normalization and ambiguity checks.
#[pyfunction]
pub fn duration(text: &str) -> Option<f64> {
    if NEGATIVE.is_match(text) {
        return None;
    }
    let mut normalized = String::with_capacity(text.len());
    let mut pos = 0;
    for word in SINGULAR.find_iter(text) {
        normalized.push_str(&text[pos..word.start()]);
        if !text[..word.start()]
            .trim_end()
            .ends_with(|c: char| c.is_ascii_digit())
        {
            normalized.push_str("1 ");
        }
        normalized.push_str(word.as_str());
        pos = word.end();
    }
    normalized.push_str(&text[pos..]);
    let mut total = 0.0;
    for c in DURATION.captures_iter(&normalized) {
        let unit = &c[2];
        let factor = if unit.starts_with("дн") || unit.starts_with("ден") {
            86400.
        } else if unit.starts_with("час") {
            3600.
        } else if unit.starts_with("мин") {
            60.
        } else {
            1.
        };
        total += c[1].replace(',', ".").parse::<f64>().ok()? * factor;
    }
    (total > 0. && total <= 366. * 86400.).then_some(total)
}

#[pyfunction]
pub fn interval(text: &str) -> (Option<f64>, String) {
    let Some(c) = INTERVAL.captures(text) else {
        return (None, text.into());
    };
    let m = c.get(0).unwrap();
    (
        duration(&c[1]),
        format!("{} {}", &text[..m.start()], &text[m.end()..]),
    )
}

#[pyclass(frozen, module = "kolonka_native")]
pub struct ScenarioRules {
    rules: RegexSet,
    negation: Regex,
    quiet: Regex,
    room: Regex,
    ambiguous: Regex,
}

#[pymethods]
impl ScenarioRules {
    #[new]
    fn new(
        patterns: Vec<Vec<String>>,
        negation: &str,
        quiet: &str,
        room: &str,
        ambiguous: &str,
    ) -> PyResult<Self> {
        let error = |e: regex::Error| PyValueError::new_err(e.to_string());
        Ok(Self {
            rules: RegexSet::new(patterns.into_iter().map(|row| row.join("|"))).map_err(error)?,
            negation: Regex::new(negation).map_err(error)?,
            quiet: Regex::new(quiet).map_err(error)?,
            room: Regex::new(room).map_err(error)?,
            ambiguous: Regex::new(ambiguous).map_err(error)?,
        })
    }
    fn classify(&self, text: &str) -> (&'static str, Option<usize>, bool) {
        let text = text.trim_matches([' ', '.', ',', ':', ';', '-', '—']);
        if self.negation.is_match(text) {
            return ("negation", None, false);
        }
        if let Some(i) = self.rules.matches(text).iter().next() {
            return ("ok", Some(i), self.quiet.is_match(text));
        }
        if self.room.is_match(text) {
            return ("room", None, false);
        }
        if self.ambiguous.is_match(text) {
            return ("ambiguous", None, false);
        }
        ("unknown", None, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interval_limits() {
        assert_eq!(duration("1,5 часа 15 минут"), Some(6300.0));
        assert_eq!(duration("час минуту"), Some(3660.0));
        assert_eq!(duration("минус 5 минут"), None);
        assert_eq!(duration("367 дней"), None);
        assert_eq!(
            interval("через 3 минуты и 5 секунд тест"),
            (Some(185.), " тест".into())
        );
    }
}
