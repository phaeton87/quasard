//! Russian conversational dates and durations. Accept a complete duration
//! before passing the normalized request to the persistent scheduler.
use crate::local;
use regex::Regex;
use std::sync::LazyLock;
fn number(t: &str) -> Option<u64> {
    if let Ok(n) = t.parse::<u64>() {
        return (1..=366 * 86400).contains(&n).then_some(n);
    }
    match t {
        "пару" | "пара" => Some(2),
        "пяти" => Some(5),
        "десяти" => Some(10),
        "пятнадцати" => Some(15),
        "двадцати" => Some(20),
        "час" => Some(1),
        _ => local::NUMBERS.single(t).filter(|n| *n > 0),
    }
}
fn scale(t: &str) -> Option<u64> {
    if t.starts_with("минут") {
        Some(60)
    } else if t.starts_with("секунд") {
        Some(1)
    } else if t.starts_with("час") {
        Some(3600)
    } else {
        None
    }
}
fn part(t: &str) -> Option<u64> {
    static UNIT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:минут(?:а|ы|у|ки|ка|ок|ку)?|секунд(?:а|у|ы|очек|ок|ку)?|час(?:а|ов|ик|ика|иков)?)$").unwrap()
    });
    let t = t
        .trim()
        .trim_start_matches("на ")
        .trim_start_matches("через ");
    let t = t.replace(" с половиной", "").replace(" с четвертью", "");
    let words = t.split_whitespace().collect::<Vec<_>>();
    let idx = words.iter().position(|w| UNIT.is_match(w))?;
    if idx != 0 && idx + 1 != words.len() {
        return None;
    }
    let unit = words[idx];
    let multiplier = scale(unit)?;
    let qty = if idx == 0 {
        words[1..].join(" ")
    } else {
        words[..idx].join(" ")
    };
    let qty = qty.trim_start_matches("на ").trim_start_matches("через ");
    let full = match qty {
        "" if matches!(
            unit,
            "минуту" | "минута" | "секунду" | "секунда" | "час" | "часик"
        ) =>
        {
            1
        }
        "пол" => return Some(multiplier / 2),
        "полтора" | "полторы" => return Some(multiplier * 3 / 2),
        "четверть" => return Some(multiplier / 4),
        "треть" => return Some(multiplier / 3),
        "три четверти" => return Some(multiplier * 3 / 4),
        n => number(n)?,
    };
    Some(full * multiplier)
}
pub fn duration(src: &str) -> Option<u64> {
    let mut total = 0u64;
    for token in src.split(" и ") {
        let t = token.trim_start_matches("на ").trim_start_matches("через ");
        let seconds = match t {
            "полчаса" | "полчасика" => 1800,
            "полминуты" => 30,
            _ => {
                let mut d = part(t)?;
                let fraction = if t.contains(" с половиной") {
                    2
                } else if t.contains(" с четвертью") {
                    4
                } else {
                    0
                };
                d += t
                    .split_whitespace()
                    .find_map(scale)?
                    .checked_div(fraction)
                    .unwrap_or(0);
                d
            }
        };
        total = total.checked_add(seconds)?;
    }
    (1..=366 * 86400).contains(&total).then_some(total)
}
fn clock(raw: &str) -> Option<(u64, u64)> {
    let mut evening = false;
    let mut night = false;
    let mut nums = vec![];
    for w in raw.split_whitespace() {
        match w {
            "в" | "на" | "завтра" | "сегодня" | "утра" | "утром" | "лучше" =>
                {}
            "дня" | "днем" | "вечером" | "вечера" => evening = true,
            "ночи" | "ночью" => night = true,
            _ => nums.push(w),
        }
    }
    let (last, minutes) = nums.split_last()?;
    let ordinal = last.strip_prefix("пол").unwrap_or(last);
    let order="первого второго третьего четвертого пятого шестого седьмого восьмого девятого десятого одиннадцатого двенадцатого".split_whitespace().position(|w|w==ordinal);
    let (mut h, m) = if let Some(before) = order {
        let previous = if before == 0 { 12 } else { before as u64 };
        let amount = match minutes {
            [] if last.starts_with("пол") => 30,
            ["пол" | "половине" | "половина"] => 30,
            ["четверть"] => 15,
            _ => number(minutes.join(" ").trim_end_matches(" минут"))?,
        };
        (previous, amount)
    } else if let ["без", rest @ ..] = minutes {
        let n = if rest == ["четверти"] {
            15
        } else {
            number(&rest.join(" "))?
        };
        if n >= 60 {
            return None;
        }
        let h = number(last)?;
        (if h == 1 { 12 } else { h.checked_sub(1)? }, 60 - n)
    } else if let [v] = nums.as_slice()
        && let Some((h, m)) = v.split_once(':')
    {
        (h.parse().ok()?, m.parse().ok()?)
    } else if let Some(h) = number(&nums.join(" ")) {
        (h, 0)
    } else {
        let (h, m) = nums.split_first()?;
        let m = m.join(" ");
        (number(h)?, number(m.trim_start_matches("ноль "))?)
    };
    if evening && h < 12 || night && (7..12).contains(&h) {
        h += 12;
    }
    if night && h == 12 {
        h = 0;
    }
    (h < 24 && m < 60).then_some((h, m))
}
pub fn offer(t: &str) -> Option<String> {
    static SUGGEST: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^мне (?:бы )?завтра (?:(?:нужно |надо )?встать (в .+)|(в .+) встать)$")
            .unwrap()
    });
    let m = SUGGEST.captures(t)?;
    let (h, min) = clock(m.get(1).or_else(|| m.get(2))?.as_str())?;
    Some(format!("будильник завтра в {h:02}:{min:02}"))
}
fn relative(t: &str) -> Option<(u64, String)> {
    let words = t.split_whitespace().collect::<Vec<_>>();
    for pos in 0..words.len() {
        if words[pos] != "через" {
            continue;
        }
        let start = if pos > 0 && scale(words[pos - 1]).is_some() {
            pos - 1
        } else {
            pos
        };
        for end in (pos + 2..=words.len().min(pos + 11)).rev() {
            if let Some(secs) = duration(&words[start..end].join(" ")) {
                let label = format!("{} {}", words[..start].join(" "), words[end..].join(" "));
                return Some((secs, label.trim().to_owned()));
            }
        }
    }
    None
}
fn corrected(t: &str) -> String {
    static CUT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r",\s*(?:ой(?: нет)?|хотя нет|нет)\s*,?\s*(?:давай )?(?:лучше )?(?:на )?")
            .unwrap()
    });
    if let Some(m) = CUT.find(t) {
        let value = &t[m.end()..];
        if number(value).is_some()
            && let Some(unit) = t[..m.start()]
                .split_whitespace()
                .find(|w| scale(w).is_some())
        {
            return format!("{value} {unit}");
        }
        return value.to_owned();
    }
    t.into()
}
pub fn canonical(t: &str) -> String {
    if chain(t).is_some() {
        return t.to_owned();
    }
    if let Some(result) = cinema(t) {
        return result;
    }
    if let Some(result) = lists(t) {
        return result;
    }
    static TIMER: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:(?:(?:поставь|поставишь|включи|запусти|заведи|установи|создай) (?:мне )?)?(?:таймер|обратный отсчет)|(?:засеки|засечешь|отсчитай)(?: мне)?)(?: |$)").unwrap()
    });
    static ALARM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:(?:(?:поставь|поставишь|включи|заведи|создай|установи) (?:мне )?)?будильник|разбуди(?:шь)?(?: меня)?)\b").unwrap()
    });
    static REMIND: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:не забудь (?:мне )?напомнить(?: мне)?|не дай мне забыть|напомни(?:шь)?(?: мне)?|напоминание)\b").unwrap()
    });
    static UNSAFE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:не надо|отмена|не ставь|передумал[а]?|если|не нужно|не хочу|не разбуди|не буди|не напоминай|пока не|не сейчас|не запускай|не включай|не ставить)\b").unwrap()
    });
    let clean = t
        .trim_start_matches("слушай, ")
        .trim_start_matches("мне бы ")
        .trim_end_matches(',')
        .replace("-ка ", " ");
    let input = clean.as_str();
    if UNSAFE.is_match(t)
        && (TIMER.is_match(input) || ALARM.is_match(input) || REMIND.is_match(input))
    {
        return "отмени вопрос".into();
    }
    if let Some(m) = REMIND.find(input) {
        let before = &input[..m.start()];
        let after = &input[m.end()..];
        if !before.trim().is_empty() && relative(before).is_none_or(|(_, title)| !title.is_empty())
        {
            return t.into();
        }
        if input.contains(" или ") {
            return "напомни".into();
        }
        let joined = format!("{before} {after}");
        if let Some((secs, title)) = relative(&joined) {
            return format!("напомни через {secs} секунд {title}").trim().into();
        }
        return format!("напомни {}", joined.trim());
    }
    if let Some(m) = ALARM.find(input) {
        let before = input[..m.start()].trim();
        if !before.is_empty()
            && !before.starts_with("завтра")
            && !before.starts_with("сегодня")
            && !before.starts_with("в ")
        {
            return t.into();
        }
        let when = format!("{before} {}", &input[m.end()..]);
        let day = if when.contains("завтра") {
            "завтра "
        } else if when.contains("сегодня") {
            "сегодня "
        } else {
            ""
        };
        if when.contains(" или ") || when.contains(" нет") || when.contains(", ой") {
            return format!("будильник {day}").trim().into();
        }
        if let Some((h, min)) = clock(&when) {
            return format!("будильник {day}в {h:02}:{min:02}");
        }
        return format!("будильник {}", when.trim());
    }
    let raw = if let Some(m) = TIMER.find(input) {
        &input[m.end()..]
    } else if let Some(start) = input
        .strip_suffix(" поставь таймер")
        .or_else(|| input.strip_suffix(" таймер"))
    {
        if duration(start).is_none() {
            return t.into();
        }
        start
    } else {
        return t.into();
    };
    let raw = corrected(raw);
    if let Some(secs) = duration(&raw) {
        return format!("таймер на {secs} секунд");
    }
    if raw.contains(" или ")
        || raw.contains(" несколько ")
        || raw.contains(" но ")
        || raw.contains('-')
        || raw.split_whitespace().any(|w| scale(w).is_some())
    {
        return "таймер".into();
    }
    format!("таймер {raw}")
}

fn lists(t: &str) -> Option<String> {
    static NOTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:(?:запиши|сохрани|закинь|добавь|внеси|создай|сделай) (?:мне )?(?:в заметки|заметку)|в заметки (?:добавь|запиши|закинь|внеси)|заметка)[:,]? (.+)$").unwrap()
    });
    static SHOW: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:(?:напомни|подскажи)(?: мне)?,? |а )?что (?:там )?(?:(?:у меня|у нас|мне|нам) )?(?:(?:(?:нужно|осталось) )?купить|в покупках|в списке покупок)$|^прочитай(?: мне)? список покупок$").unwrap()
    });
    static SHOP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:(?:(?:можешь )?(?:добавь|добавишь|добавить|закинь|кинь|внеси|впиши|занеси|запиши) (?:в покупки|в список покупок)|(?:в покупки|в список покупок)(?: добавь| занеси| запиши| закинь)?|(?:мне|нам|надо) бы купить|купи) (.+)|(?:внеси|кинь|закинь|добавь|впиши|запиши) (.+) в (?:список покупок|покупки))$").unwrap()
    });
    static REJECT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:если|отмена|не надо|передумал[а]?|не добавляй|не покупай|не записывай|или|если бы|включи|выключи|запусти|напомни|поставь|прибери|пропылесось|разбуди)\b").unwrap()
    });
    if let Some(m) = NOTE.captures(t) {
        return Some(format!("запиши заметку {}", &m[1]));
    }
    if SHOW.is_match(t) {
        return Some("список покупок".into());
    }
    if let Some(m) = SHOP.captures(t) {
        let list = m.get(1).or_else(|| m.get(2))?.as_str();
        if REJECT.is_match(list) {
            return Some("отмени вопрос".into());
        }
        return Some(format!("добавь в покупки {list}"));
    }
    None
}

pub fn play_command(t: &str) -> Option<&'static str> {
    let t = t
        .trim_start_matches("а ")
        .trim_start_matches("подскажи, ")
        .trim_start_matches("скажи мне ");
    Some(match t {
        "пропусти эту песню"
        | "пропусти трек"
        | "скипни этот трек"
        | "поставь следующую песню"
        | "переключи на следующий трек"
        | "следующий трек"
        | "следующая песня" => "next",
        "верни прошлую песню"
        | "переключи на прошлый трек"
        | "предыдущий трек"
        | "предыдущая песня"
        | "поставь предыдущий трек" => "prev",
        "музыку на паузу"
        | "выключи музыку"
        | "останови музыку"
        | "приостанови воспроизведение музыки"
        | "выруби музыку"
        | "останови песню"
        | "притормози музыку"
        | "поставь музыку на паузу" => "pause",
        "сними музыку с паузы"
        | "пусть музыка играет дальше"
        | "возобнови воспроизведение музыки"
        | "возобнови музыку"
        | "продолжи музыку" => "resume",
        "какая песня на очереди" | "какой трек на очереди" | "что следующее в очереди" => {
            "queue"
        }
        "как называется эта песня"
        | "что за песня сейчас играет"
        | "как называется трек который сейчас играет"
        | "что сейчас за трек"
        | "что играет"
        | "какая песня играет"
        | "что за трек"
        | "что сейчас играет" => "what",
        "вруби музыку"
        | "хочу музычки"
        | "включи музыку"
        | "включи волну"
        | "включи мою волну"
        | "врубишь мою волну"
        | "поставь музыку" => "wave",
        _ => return None,
    })
}
fn cinema(t: &str) -> Option<String> {
    static FILM: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:слушай, |ты |не мог бы ты )?(?:(?:мне |нам )?(?:включи(?:шь)?|вруби(?:шь)?|поставь|поставить|давай(?:-ка)? посмотрим) (?:мне |нам )?)(фильм|кино|сериал) (.{1,120})$").unwrap()
    });
    static UNSAFE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(?:не надо|отмена|отмени|позже|сегодня в|завтра|через|или|если|не сейчас|но не|потом|передумал[а]?|не включай|и включи|и выключи)\b").unwrap()
    });
    let m = FILM.captures(t)?;
    if UNSAFE.is_match(&m[2]) {
        return Some("отмени вопрос".into());
    }
    Some(format!(
        "включи {} {}",
        if &m[1] == "сериал" {
            "сериал"
        } else {
            "фильм"
        },
        &m[2]
    ))
}
pub fn chain(t: &str) -> Option<(String, String)> {
    let (a, b) = t.split_once(" и ")?;
    for (track, timer) in [(a, b), (b, a)] {
        if play_command(track).is_none() {
            continue;
        }
        let rest = timer.trim_start_matches("поставь ");
        let secs = if let Some(v) = rest.strip_prefix("таймер на ") {
            duration(v)?
        } else {
            match rest {
                "пятиминутный таймер" => 300,
                "десятиминутный таймер" => 600,
                _ => return None,
            }
        };
        return Some((format!("таймер на {secs} секунд"), track.into()));
    }
    None
}
