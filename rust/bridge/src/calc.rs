//! Bounded arithmetic for local questions, with no eval or external calls.
use regex::Regex;
use std::sync::LazyLock;
const INVALID: &str = "Не удалось безопасно посчитать это выражение. Уточни числа и действие.";
fn show(v: f64) -> String {
    if !v.is_finite() || v.abs() > 1e15 {
        return "Число слишком большое для этого вычисления".into();
    }
    format!("{v:.8}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', ",")
}
struct Parser<'a> {
    text: &'a str,
    left: usize,
}
impl Parser<'_> {
    fn take(&mut self, t: &str) -> bool {
        self.text = self.text.trim_start();
        if let Some(rest) = self.text.strip_prefix(t) {
            self.text = rest;
            true
        } else {
            false
        }
    }
    fn eval(&mut self, min: u8) -> Result<f64, &'static str> {
        if self.left == 0 {
            return Err(INVALID);
        }
        self.left -= 1;
        let mut v = if self.take("(") {
            let x = self.eval(0)?;
            if !self.take(")") {
                return Err(INVALID);
            }
            x
        } else if self.take("-") {
            -self.eval(3)?
        } else if self.take("+") {
            self.eval(3)?
        } else {
            let n = self
                .text
                .bytes()
                .take_while(|c| c.is_ascii_digit() || *c == b'.')
                .count();
            let x = self.text[..n].parse::<f64>().map_err(|_| INVALID)?;
            self.text = &self.text[n..];
            if x > 1e12 {
                return Err(INVALID);
            }
            x
        };
        loop {
            self.text = self.text.trim_start();
            let op = if self.text.starts_with("**") {
                b'^'
            } else {
                self.text.as_bytes().first().copied().unwrap_or(0)
            };
            let rank = match op {
                b'+' | b'-' => 1,
                b'*' | b'/' | b'%' => 2,
                b'^' => 4,
                _ => break,
            };
            if rank < min {
                break;
            }
            self.text = self
                .text
                .get(if op == b'^' { 2 } else { 1 }..)
                .ok_or(INVALID)?;
            let w = self.eval(if op == b'^' { rank } else { rank + 1 })?;
            v = match op {
                b'+' => v + w,
                b'-' => v - w,
                b'*' => v * w,
                b'/' | b'%' if w == 0. => return Err("На ноль делить нельзя."),
                b'/' => v / w,
                b'%' => v - (v / w).floor() * w,
                b'^' if w.abs() <= 12. && v.abs() <= 1e6 => v.powf(w),
                _ => return Err(INVALID),
            };
            if !v.is_finite() || v.abs() > 1e15 {
                return Err(INVALID);
            }
        }
        Ok(v)
    }
}
static UNITS: &[(&str, f64, &str, [&str; 3])] = &[
    (
        "length",
        0.001,
        "мм миллиметр",
        ["миллиметр", "миллиметра", "миллиметров"],
    ),
    (
        "length",
        0.01,
        "см сантиметр",
        ["сантиметр", "сантиметра", "сантиметров"],
    ),
    ("length", 1., "м метр", ["метр", "метра", "метров"]),
    (
        "length",
        1000.,
        "км километр",
        ["километр", "километра", "километров"],
    ),
    ("length", 0.0254, "дюйм", ["дюйм", "дюйма", "дюймов"]),
    ("length", 0.3048, "фут", ["фут", "фута", "футов"]),
    (
        "length",
        1609.344,
        "милю миля мили миль миле",
        ["миля", "мили", "миль"],
    ),
    ("mass", 1., "г грамм", ["грамм", "грамма", "граммов"]),
    (
        "mass",
        1000.,
        "кг килограмм",
        ["килограмм", "килограмма", "килограммов"],
    ),
    ("mass", 1e6, "тонн", ["тонна", "тонны", "тонн"]),
    ("mass", 453.59237, "фунт", ["фунт", "фунта", "фунтов"]),
    (
        "volume",
        1.,
        "мл миллилитр",
        ["миллилитр", "миллилитра", "миллилитров"],
    ),
    ("volume", 1000., "л литр", ["литр", "литра", "литров"]),
    (
        "volume",
        3785.411784,
        "галлон",
        ["галлон", "галлона", "галлонов"],
    ),
    ("time", 1., "секунд", ["секунда", "секунды", "секунд"]),
    ("time", 60., "минут", ["минута", "минуты", "минут"]),
    ("time", 3600., "час", ["час", "часа", "часов"]),
    (
        "time",
        86400.,
        "суток день дня дней дни сутки сутках дне",
        ["день", "дня", "дней"],
    ),
    ("time", 604800., "недел", ["неделя", "недели", "недель"]),
];
fn convert(a: &str, b: &str, num: f64, phrase: bool) -> Option<String> {
    let unit = |k: &str| {
        UNITS.iter().find(|u| {
            u.2.split_whitespace()
                .any(|n| n == k || n.chars().count() > 2 && k.starts_with(n))
        })
    };
    let (x, y) = (unit(a)?, unit(b)?);
    if x.0 != y.0 {
        return Some("Эти единицы измеряют разные величины.".into());
    }
    let v = num * x.1 / y.1;
    let n = v as u64;
    let form = if v.fract() != 0. {
        1
    } else if (11..=14).contains(&(n % 100)) {
        2
    } else {
        match n % 10 {
            1 => 0,
            2..=4 => 1,
            _ => 2,
        }
    };
    let result = format!("{} {}.", show(v), y.3[form]);
    Some(if phrase {
        format!("В {a} — {result}")
    } else {
        result
    })
}
pub fn calculate(t: &str) -> Option<String> {
    static PERCENT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(\d+(?:\.\d+)?) процент\w* от (\d+(?:\.\d+)?)$").unwrap());
    static CHANGE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(\d+(?:\.\d+)?) (плюс|минус) (\d+(?:\.\d+)?) процент\w*$").unwrap()
    });
    static CONVERT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(\d+(?:\.\d+)?) ([а-яa-z]+) в ([а-яa-z]+)$").unwrap());
    static HOW: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^сколько (?:же )?([а-яa-z]+) (?:в|во) (?:одном |одной |1 )?([а-яa-z]+)$")
            .unwrap()
    });
    if let Some(c) = HOW.captures(t) {
        return convert(&c[2], &c[1], 1., true);
    }
    let input = [
        "сколько будет ",
        "чему равно ",
        "чему равен ",
        "посчитай ",
        "вычисли ",
        "сколько составляет ",
        "переведи ",
        "сколько ",
    ]
    .iter()
    .find_map(|p| t.strip_prefix(p))
    .unwrap_or(t)
    .replace(',', ".");
    if let Some(c) = CONVERT.captures(&input) {
        return convert(&c[2], &c[3], c[1].parse().ok()?, false);
    }
    if let Some(c) = PERCENT.captures(&input) {
        return Some(format!(
            "{}.",
            show(c[1].parse::<f64>().ok()? * c[2].parse::<f64>().ok()? / 100.)
        ));
    }
    if let Some(c) = CHANGE.captures(&input) {
        let delta = c[3].parse::<f64>().ok()? / 100.;
        return Some(format!(
            "{}.",
            show(c[1].parse::<f64>().ok()? * (1. + if &c[2] == "плюс" { delta } else { -delta }))
        ));
    }
    let mut expression = input;
    for (k, v) in [
        ("в квадрате", "**2"),
        ("в кубе", "**3"),
        ("в степени", "**"),
        ("помножить на", "*"),
        ("умножить на", "*"),
        ("умножь на", "*"),
        ("умножить", "*"),
        ("поделить на", "/"),
        ("разделить на", "/"),
        ("раздели на", "/"),
        ("делить на", "/"),
        ("плюс", "+"),
        ("минус", "-"),
    ] {
        expression = expression.replace(k, v);
    }
    if let Some(x) = expression
        .trim_start_matches("квадратный ")
        .strip_prefix("корень из ")
    {
        let v = x.replace(' ', "").parse::<f64>().ok()?;
        return Some(if v < 0. {
            "Корень из отрицательного числа не извлекается.".into()
        } else {
            format!("{}.", show(v.sqrt()))
        });
    }
    if !expression
        .bytes()
        .all(|b| b.is_ascii_digit() || b" .()+*/%-".contains(&b))
        || !expression.bytes().any(|b| b"+*/%-".contains(&b))
    {
        return None;
    }
    if expression.len() > 250 {
        return Some("Слишком длинное выражение.".into());
    }
    let mut parser = Parser {
        text: &expression,
        left: 80,
    };
    Some(match parser.eval(0) {
        Ok(x) if parser.text.trim().is_empty() => format!("{}.", show(x)),
        Ok(_) => INVALID.to_owned(),
        Err(e) => e.to_owned(),
    })
}
#[test]
fn arithmetic() {
    for (expr, answer) in [
        ("2+3*4", "14."),
        ("10 процентов от 50", "5."),
        ("минус 2 в квадрате", "-4."),
        ("5 кг в граммах", "5000 граммов."),
        ("5/0", "На ноль делить нельзя."),
        ("2**30", INVALID),
        ("1 + (5*2)", "11."),
    ] {
        assert_eq!(calculate(expr).as_deref(), Some(answer));
    }
    assert_eq!(calculate("поставь музыку"), None);
}
