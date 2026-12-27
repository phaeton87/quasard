use anyhow::{Context, Result, ensure};
use regex::Regex;
use std::{collections::HashMap, sync::LazyLock};

const SYMBOLS: &str = "_~|!+,-.:;?абвгдежзийклмнопрстуфхцчшщъыьэюяё–… ";
static WH: &str = "кто кого кому кем ком что чего чему чем че чо где куда откуда когда почему зачем как почем отчего насколько сколько скольких скольким сколькими какой какая какое какие какого каких какому каким какими каком какую чей чья чье чьи чьего чьей чьих чьему чьим чьими чьем чью который которая которое которые которого которой которых которому которым которыми котором которую каков какова каково каковы";
static FILL: &str = "а ну и так вот слышь слушай скажите скажи пожалуйста вобще вообще типа короче";

pub fn normalize(input: &str) -> Result<String> {
    let mut text = String::new();
    for c in input.trim().to_lowercase().chars() {
        match c {
            '—' => text.push('–'),
            '‑' => text.push('-'),
            '\n' => {
                if !text.ends_with([',', ';', ':', '.', '!', '?']) {
                    text.push('.');
                }
                text.push(' ');
            }
            c if SYMBOLS[3..].contains(c) => text.push(c),
            _ => {}
        }
    }
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    ensure!(
        text.chars().any(|c| matches!(c, 'а'..='я' | 'ё')),
        "no speech"
    );
    Ok(text)
}

fn kind(s: &str) -> i64 {
    static TAG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"[, ]+(правда|верно|да|не так ли|не правда ли|разве не так|ведь так|ведь|а)\?$")
            .unwrap()
    });
    let mut s = s.trim();
    if s.ends_with("?!") || s.ends_with("?..") || s.ends_with("?...") {
        s = s.trim_end_matches(['.', '!']);
    }
    if !s.ends_with('?') {
        return if s.ends_with('!') { 5 } else { 0 };
    }
    let s = s.replace('+', "").replace('ё', "е");
    if TAG.is_match(&s) {
        return 4;
    }
    let words = s
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty());
    if words
        .clone()
        .take(8)
        .filter(|w| !FILL.split_whitespace().any(|f| f == *w))
        .take(4)
        .any(|w| WH.split_whitespace().any(|q| q == w))
    {
        1
    } else if words.into_iter().any(|w| w == "или") {
        3
    } else {
        2
    }
}

fn bare(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphabetic())
        .collect::<String>()
        .to_lowercase()
}

type Input = (Vec<i64>, Vec<i64>, Vec<i64>);
pub fn encode(input: &str, marked: &str) -> Result<Input> {
    static SEPARATOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[.!?] +").unwrap());
    let mut marks = HashMap::new();
    for word in input.split_whitespace().filter(|w| w.contains('*')) {
        marks.insert(bare(word), word.contains("**"));
    }
    let mut types = vec![0];
    let mut focus = vec![0];
    let mut pos = 0;
    for end in SEPARATOR
        .find_iter(marked)
        .map(|m| m.end())
        .chain([marked.len()])
    {
        let sentence = &marked[pos..end];
        pos = end;
        let mut emph = false;
        for word in sentence.split_inclusive(' ') {
            let mark = marks.remove(&bare(word));
            emph |= mark == Some(true);
            for c in word.chars() {
                focus.push(if mark.is_some() && !" .,!?;:…–".contains(c) {
                    3
                } else {
                    0
                });
            }
        }
        let typ = kind(sentence) + if emph { 6 } else { 0 };
        types.resize(focus.len(), typ);
    }
    ensure!(types.len() > 1, "no tokens");
    types[0] = types[1];
    focus[0] = focus[1];
    types.push(*types.last().unwrap());
    focus.push(0);
    let seq = format!("|{marked}~")
        .chars()
        .map(|c| {
            SYMBOLS
                .chars()
                .position(|x| x == c)
                .map(|i| i as i64)
                .context("unknown symbol")
        })
        .collect::<Result<Vec<_>>>()?;
    ensure!(
        seq.len() == types.len() && types.len() == focus.len(),
        "token dimensions"
    );
    Ok((seq, types, focus))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inflection() {
        for (text, code) in [
            ("кот+орый ч+ас?", 1),
            ("уже?", 2),
            ("день или ночь?", 3),
            ("пора, да?", 4),
            ("да!", 5),
            ("ночь.", 0),
        ] {
            assert_eq!(kind(text), code);
        }
        let (tokens, types, focus) = encode("Да. Уже?", "д+а. уж+е?").unwrap();
        assert_eq!(tokens[0], 2);
        assert_eq!(tokens.last(), Some(&1));
        assert_eq!(&types[..6], &[0; 6]);
        assert_eq!(&types[6..], &[2; 6]);
        assert!(focus.iter().all(|&x| x == 0));
    }
    #[test]
    fn plain_text() {
        assert_eq!(normalize("Да!\nПока\nНет").unwrap(), "да! пока. нет");
        assert!(normalize("?!").is_err());
    }
}
