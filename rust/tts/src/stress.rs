//! Contextual homographs followed by the Silero n-gram stress model.
use anyhow::{Context, Result, ensure};
use regex::Regex;
use std::{collections::HashMap, fs, path::Path, sync::LazyLock};
use tch::{CModule, IValue, Kind, Tensor};

type Dict<T> = HashMap<String, T>;
pub struct Stress {
    words: Dict<Vec<String>>,
    phrases: Dict<Vec<(String, String)>>,
    vocab: Dict<i64>,
    exceptions: Dict<(i64, i64)>,
    context: CModule,
    accent: CModule,
}

fn load<T: serde::de::DeserializeOwned>(dir: &Path, key: &str) -> Result<T> {
    Ok(serde_json::from_slice(&fs::read(dir.join(key))?)?)
}

fn russian(c: char) -> bool {
    matches!(c, 'а'..='я' | 'ё')
}
fn vowel(c: char) -> bool {
    "аоуыэиеяёю".contains(c)
}
fn clean(s: &str, before: bool) -> String {
    static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+([.,!?])").unwrap());
    static DASHES: LazyLock<Regex> = LazyLock::new(|| Regex::new("-{2,}").unwrap());
    let s = s.replace(|c: char| !russian(c) && !" .!?,-".contains(c), "");
    let s = DASHES.replace_all(&s, " - ");
    let mut result = String::new();
    for c in SPACES.replace_all(&s, "$1").chars() {
        if ".,!?".contains(c) && result.ends_with(c) {
            continue;
        }
        if c != ' ' && result.ends_with(['.', ',', '!', '?']) {
            result.push(' ');
        }
        result.push(c);
    }
    let result = result.split_whitespace().collect::<Vec<_>>().join(" ");
    if before {
        let mut chars = result
            .trim_start_matches([' ', '.', ',', '!', '?', '-'])
            .chars();
        let Some(ch) = chars.next() else {
            return String::new();
        };
        let mut s = ch.to_uppercase().to_string() + chars.as_str();
        if let Some((i, _)) = s.char_indices().rev().nth(149) {
            s.drain(..i);
        }
        s
    } else {
        let mut s = result;
        if !s.is_empty() && !s.ends_with(['.', '!', '?']) {
            s.push('.');
        }
        s.chars().take(150).collect()
    }
}
fn wordpiece(input: &str, vocab: &Dict<i64>) -> Result<Vec<i64>> {
    static TOKEN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[/?HOMO\]|[а-яёА-ЯЁ]+|[^\s]").unwrap());
    let mut out = vec![vocab["[CLS]"]];
    for m in TOKEN.find_iter(input) {
        let mut word = m.as_str();
        let base = out.len();
        while !word.is_empty() {
            let mut prefix = word.len();
            loop {
                if prefix == 0 {
                    out.truncate(base);
                    out.push(vocab["[UNK]"]);
                    word = "";
                    break;
                }
                let piece = &word[..prefix];
                let id = if out.len() == base {
                    vocab.get(piece)
                } else {
                    vocab.get(&format!("##{piece}"))
                };
                if let Some(&id) = id {
                    out.push(id);
                    word = &word[prefix..];
                    break;
                }
                prefix = piece.char_indices().next_back().unwrap().0;
            }
        }
    }
    out.push(vocab["[SEP]"]);
    ensure!(out.len() <= 512, "context too large");
    Ok(out)
}
fn phrase<'a>(choices: &'a [(String, String)], input: &str) -> Option<&'a str> {
    let boundary = |ch: char| !russian(ch) && ch != '-';
    let s = input.to_lowercase();
    choices
        .iter()
        .filter_map(|(p, v)| {
            let i = s.find(p)?;
            (s[..i].chars().next_back().is_none_or(boundary)
                && s[i + p.len()..].chars().next().is_none_or(boundary))
            .then_some((i, v.as_str()))
        })
        .min_by_key(|(i, _)| *i)
        .map(|(_, v)| v)
}

impl Stress {
    pub fn new(dir: &Path) -> Result<Self> {
        let vocab: Dict<i64> = load(dir, "vocab.json")?;
        for word in ["[HOMO]", "[/HOMO]", "[CLS]", "[SEP]", "[UNK]", "[PAD]"] {
            ensure!(vocab.contains_key(word), "incomplete vocabulary");
        }
        Ok(Self {
            words: load(dir, "homo.json")?,
            phrases: load(dir, "phrases.json")?,
            exceptions: load(dir, "exceptions.json")?,
            vocab,
            context: CModule::load(dir.join("homo.pt"))?,
            accent: CModule::load(dir.join("accent.pt"))?,
        })
    }
    fn homographs(&self, text: &str) -> Result<String> {
        static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new("[а-яё+]+").unwrap());
        let mut spans = Vec::new();
        let mut rows = Vec::new();
        let mut start = Vec::new();
        let mut end = Vec::new();
        for m in WORD.find_iter(text) {
            let w = m.as_str();
            if !self.words.contains_key(w) && !self.phrases.contains_key(w) {
                continue;
            }
            let marked = format!(
                "{} [HOMO] {w} [/HOMO] {}",
                clean(&text[..m.start()], true),
                clean(&text[m.end()..], false)
            );
            if let Some(v) = self
                .phrases
                .get(w)
                .and_then(|choices| phrase(choices, &marked))
            {
                spans.push((m, Some(v)));
                continue;
            }
            if !self.words.contains_key(w) {
                continue;
            }
            let tokens = wordpiece(&marked, &self.vocab)?;
            let index = |key: &str| {
                tokens
                    .iter()
                    .position(|&id| id == self.vocab[key])
                    .map(|i| i as i64)
                    .context("missing homograph marker")
            };
            start.push(index("[HOMO]")?);
            end.push(index("[/HOMO]")?);
            rows.push(tokens);
            spans.push((m, None));
        }
        let mut answers = Vec::new();
        if let Some(size) = rows.iter().map(Vec::len).max() {
            for row in &mut rows {
                row.resize(size, self.vocab["[PAD]"]);
            }
            let ids = Tensor::from_slice(&rows.concat()).view([rows.len() as i64, -1]);
            let outputs = self.context.forward_ts(&[
                ids,
                Tensor::from_slice(&start),
                Tensor::from_slice(&end),
            ])?;
            answers =
                Vec::<i64>::try_from(outputs.sigmoid().round().to_kind(Kind::Int64).view([-1]))?;
        }
        let mut answers = answers.into_iter();
        let mut result = String::new();
        let mut pos = 0;
        for (m, replacement) in spans {
            result.push_str(&text[pos..m.start()]);
            result.push_str(match replacement {
                Some(s) => s,
                None => self.words[m.as_str()]
                    .get(answers.next().context("missing prediction")? as usize)
                    .context("unknown homograph")?,
            });
            pos = m.end();
        }
        result.push_str(&text[pos..]);
        Ok(result)
    }
    pub fn apply(&self, text: &str) -> Result<String> {
        static TOKENS: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"[\s.,!?;:]+|[^\s.,!?;:]+").unwrap());
        let sentence = self.homographs(text)?;
        let mut raw = Vec::new();
        let mut inputs = Vec::new();
        for token in TOKENS.find_iter(&sentence) {
            for (i, part) in token.as_str().split_inclusive('-').enumerate() {
                raw.push((part, i > 0 && part == "то"));
                inputs.push(part.chars().filter(|&c| russian(c)).collect::<String>());
            }
        }
        let (stress, yo): (Tensor, Tensor) = self
            .accent
            .forward_is(&[IValue::StringList(inputs.clone())])?
            .try_into()?;
        let predictions = |t: Tensor| -> Result<Vec<i64>> {
            let (prob, index) = t.softmax(1, Kind::Float).max_dim(1, false);
            Ok(Vec::<i64>::try_from(
                index.masked_fill(&prob.le(0.5), -1i64),
            )?)
        };
        let (stress, yo) = (predictions(stress)?, predictions(yo)?);
        ensure!(
            stress.len() == raw.len() && yo.len() == raw.len(),
            "accentor output shape"
        );
        let mut out = String::new();
        for (i, (w, skip)) in raw.into_iter().enumerate() {
            if inputs[i].is_empty() || skip {
                out.push_str(w);
                continue;
            }
            out.push_str(&accent_word(
                w,
                self.exceptions.get(&inputs[i]).copied(),
                stress[i],
                yo[i],
            ));
        }
        Ok(out)
    }
}

fn accent_word(word: &str, exception: Option<(i64, i64)>, prediction: i64, yo: i64) -> String {
    let mut chars: Vec<_> = word.chars().collect();
    let manual = word.contains('+');
    if word.contains('ё') {
        return if manual {
            word.into()
        } else {
            word.replace('ё', "+ё")
        };
    }
    let vowels: Vec<_> = chars
        .iter()
        .enumerate()
        .filter_map(|(i, &c)| vowel(c).then_some(i))
        .collect();
    let (stress, replace) = if let Some((index, replace)) = exception {
        (Some(index as usize), Some(replace as usize))
    } else {
        let pos = if vowels.len() == 1 {
            vowels.first()
        } else {
            vowels.get(prediction as usize)
        }
        .copied();
        let e = if yo > 0 {
            chars
                .iter()
                .enumerate()
                .filter(|&(_, c)| *c == 'е')
                .nth(yo as usize - 1)
                .map(|(i, _)| i)
        } else {
            None
        };
        (pos, e.filter(|i| manual || Some(*i) == pos))
    };
    if let Some(i) = replace
        && chars.get(i) == Some(&'е')
        && (!manual || (i > 0 && chars[i - 1] == '+'))
    {
        chars[i] = 'ё';
    }
    if let Some(i) = stress
        && !manual
        && i < chars.len()
    {
        chars.insert(i, '+');
    }
    chars.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accents() {
        assert_eq!(accent_word("всё", None, 1, 0), "вс+ё");
        assert_eq!(accent_word("день", None, -1, 0), "д+ень");
        assert_eq!(accent_word("ча+сы", None, 0, 0), "ча+сы");
        assert_eq!(accent_word("перепрыгивает", None, 2, 0), "перепр+ыгивает");
        assert_eq!(accent_word("его", Some((2, -1)), 0, 0), "ег+о");
    }
    #[test]
    fn context_window() {
        assert_eq!(clean(" быстрая  коричневая ", true), "Быстрая коричневая");
        assert_eq!(
            clean("  перепрыгивает через  ", false),
            "перепрыгивает через."
        );
    }
}
