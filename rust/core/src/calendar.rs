//! Work in civil dates; conversion to/from UNIX seconds stays in the bridge's
//! ZoneInfo instance, using exactly its installed timezone data and fold handling.
use chrono::{Datelike, Days, NaiveDate};
use pyo3::{exceptions::PyValueError, prelude::*};
use regex::Regex;
use std::sync::LazyLock;

type Date = (i32, u32, u32);
type Clock = (u32, u32);
type Local = (i32, u32, u32, u32, u32);
type Parsed = (Option<Local>, Vec<u32>, String);

fn date((y, m, d): Date) -> PyResult<NaiveDate> {
    NaiveDate::from_ymd_opt(y, m, d).ok_or_else(|| PyValueError::new_err("invalid date"))
}

static DAYS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r"\b(?:(по будням|каждый будний день)|(по выходным|каждые выходные)|каждый день|ежедневно)\b").unwrap()
});
static RELATIVE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:сегодня|завтра|послезавтра)\b").unwrap());
static NUMERIC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([0-9]{1,2})[./]([0-9]{1,2})(?:[./](20[0-9]{2}))?\b").unwrap());
static TIME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(?:в|на)\s+([0-9]{1,2})(?::|\s+(?:час\w*\s+)?)?([0-9]{2})?\s*(утра|вечера|дня|ночи)?\b",
    )
    .unwrap()
});

#[pyclass(frozen, module = "kolonka_native")]
pub struct Calendar {
    months: Vec<String>,
    named: Regex,
    recurring: Vec<Regex>,
    specific: Vec<Regex>,
}

#[pymethods]
impl Calendar {
    #[new]
    fn new(months: Vec<String>, weekdays: Vec<String>) -> PyResult<Self> {
        let compile = |s: String| Regex::new(&s).map_err(|e| PyValueError::new_err(e.to_string()));
        let named = compile(format!(
            r"\b([0-9]{{1,2}}) ({})(?: (20[0-9]{{2}})(?: года)?)?\b",
            months.join("|")
        ))?;
        let mut recurring = vec![];
        let mut specific = vec![];
        for word in weekdays {
            recurring.push(compile(format!(
                r"\b(?:каждый|каждую|каждое|по) (?:{word})\b"
            ))?);
            specific.push(compile(format!(
                r"\b(?:в|на) (?:следующий |следующую |следующее )?(?:{word})\b"
            ))?);
        }
        Ok(Self {
            months,
            named,
            recurring,
            specific,
        })
    }

    fn parse(&self, mut n: String, today: Date, clock: Clock) -> PyResult<Parsed> {
        let today = date(today)?;
        let mut days = vec![];
        for c in DAYS.captures_iter(&n) {
            if c.get(1).is_some() {
                days = (0..5).collect();
                break;
            }
            if c.get(2).is_some() {
                days = vec![5, 6];
            } else if days.is_empty() {
                days = (0..7).collect();
            }
        }
        for (i, pat) in self.recurring.iter().enumerate() {
            if pat.is_match(&n) {
                days = vec![i as u32];
                n = pat.replace_all(&n, "").into_owned();
            }
        }
        n = DAYS.replace_all(&n, "").into_owned();
        let mut target = None;
        let mut weekday = false;
        if let Some(c) = self.named.captures(&n).or_else(|| NUMERIC.captures(&n)) {
            let month = c[2].parse::<u32>().unwrap_or_else(|_| {
                self.months
                    .iter()
                    .position(|v| v == &c[2])
                    .map_or(0, |i| i as u32 + 1)
            });
            let day = c[1].parse().unwrap_or(0);
            let year = c.get(3).and_then(|m| m.as_str().parse().ok());
            target = NaiveDate::from_ymd_opt(year.unwrap_or(today.year()), month, day);
            if year.is_none() && target.is_some_and(|d| d < today) {
                target = NaiveDate::from_ymd_opt(today.year() + 1, month, day);
            }
            if target.is_none() {
                return Ok((None, days, n));
            }
            n.replace_range(c.get(0).unwrap().range(), "");
        }
        for (i, pat) in self.specific.iter().enumerate() {
            if let Some(m) = pat.find(&n) {
                let mut delta = (7 + i as u32 - today.weekday().num_days_from_monday()) % 7;
                if delta == 0 && m.as_str().contains("следующ") {
                    delta = 7;
                }
                target = Some(today + Days::new(delta.into()));
                weekday = true;
                n.replace_range(m.range(), "");
            }
        }
        let Some(c) = TIME.captures(&n) else {
            return Ok((None, days, n));
        };
        let mut h = c[1].parse::<u32>().unwrap_or(24);
        let m = c
            .get(2)
            .map_or(0, |v| v.as_str().parse::<u32>().unwrap_or(60));
        match c.get(3).map(|v| v.as_str()) {
            Some("вечера" | "дня") if h < 12 => h += 12,
            Some("ночи") if (10..12).contains(&h) => h += 12,
            Some("ночи" | "утра") if h == 12 => h = 0,
            _ => {}
        }
        if h > 23 || m > 59 {
            return Ok((None, days, n));
        }
        let offset = if n.contains("послезавтра") {
            2
        } else if n.contains("завтра") {
            1
        } else {
            0
        };
        let mut due = target.unwrap_or_else(|| today + Days::new(offset));
        if (due, (h, m)) <= (today, clock) {
            if (n.contains("сегодня") && days.is_empty()) || (target.is_some() && !weekday) {
                return Ok((None, days, n));
            }
            due = due + Days::new(if weekday { 7 } else { 1 });
        }
        if !days.is_empty() {
            for _ in 0..7 {
                if days.contains(&due.weekday().num_days_from_monday()) {
                    break;
                }
                due = due + Days::new(1);
            }
        }
        n.replace_range(c.get(0).unwrap().range(), "");
        Ok((
            Some((due.year(), due.month(), due.day(), h, m)),
            days,
            RELATIVE.replace_all(&n, "").into_owned(),
        ))
    }
}
