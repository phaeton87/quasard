//! Streaming speech output. Byte offsets are only used at UTF-8 boundaries,
//! length limits are in Unicode characters, as in the station's dialogue.
use pyo3::prelude::*;
use regex::Regex;
use std::sync::LazyLock;

fn pattern(source: &str) -> Regex {
    Regex::new(source).expect("constant dialogue expression")
}
static END: LazyLock<Regex> = LazyLock::new(|| pattern(r#"([.!?…;]+[»")]*|\n)(\s+|$)"#));
static DECIMAL: LazyLock<Regex> = LazyLock::new(|| pattern(r"\d\.$"));
static SOFT: LazyLock<Regex> = LazyLock::new(|| pattern(r"[,:—–]\s+"));

#[pyclass(module = "kolonka_native", get_all)]
pub struct SentenceSplitter {
    quick_start: bool,
    buf: String,
    first_min: usize,
    soft_max: usize,
    count: usize,
}

impl SentenceSplitter {
    fn next_cut(&self) -> Option<usize> {
        let need = if self.count == 0 { self.first_min } else { 2 };
        for m in END.find_iter(&self.buf) {
            if self.quick_start && m.end() == self.buf.len() && DECIMAL.is_match(&self.buf) {
                continue;
            }
            if self.buf[..m.end()].trim().chars().count() >= need {
                return Some(m.end());
            }
        }
        let quick = self.quick_start && self.count == 0;
        let limit = if quick { 30 } else { self.soft_max };
        if self.buf.chars().count() > limit {
            let pos = SOFT.find_iter(&self.buf).last()?.end();
            if self.buf[..pos].chars().count() >= if quick { 18 } else { 30 } {
                return Some(pos);
            }
        }
        None
    }
}

#[pymethods]
impl SentenceSplitter {
    #[new]
    #[pyo3(signature=(first_min=12, soft_max=120, *, quick_start=false))]
    fn new(first_min: usize, soft_max: usize, quick_start: bool) -> Self {
        Self {
            quick_start,
            buf: String::new(),
            first_min,
            soft_max,
            count: 0,
        }
    }
    fn feed(&mut self, chunk: &str) -> Vec<String> {
        self.buf.push_str(chunk);
        let mut result = Vec::new();
        while let Some(n) = self.next_cut() {
            let sentence = self.buf[..n].trim();
            if !sentence.is_empty() {
                result.push(sentence.to_owned());
                self.count += 1;
            }
            self.buf.drain(..n);
        }
        result
    }
    fn flush(&mut self) -> Vec<String> {
        let rest = std::mem::take(&mut self.buf);
        let rest = rest.trim();
        if rest.is_empty() {
            Vec::new()
        } else {
            vec![rest.to_owned()]
        }
    }
}

#[pyfunction]
pub fn clean_for_speech(text: &str) -> String {
    static THINK: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?s)<think>.*?</think>"));
    static LINK: LazyLock<Regex> = LazyLock::new(|| pattern(r"\[([^\]]+)\]\([^)]+\)"));
    static MARKUP: LazyLock<Regex> = LazyLock::new(|| pattern(r"[*_#`>|]+"));
    static LIST: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?m)^\s*([-•]|\d+[.)])\s+"));
    let plain = THINK.replace_all(text, "");
    let plain = LINK.replace_all(&plain, "$1");
    let plain = MARKUP.replace_all(&plain, "");
    LIST.replace_all(&plain, "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunks_and_decimals() {
        let mut s = SentenceSplitter::new(3, 120, true);
        assert!(s.feed("Значение 3.").is_empty());
        assert_eq!(s.feed("14. Да! Уточнение"), ["Значение 3.14.", "Да!"]);
        assert_eq!(s.flush(), ["Уточнение"]);
        assert!(s.flush().is_empty());
    }
    #[test]
    fn speech_removes_formatting() {
        assert_eq!(
            clean_for_speech("<think>\nвнутри\n</think>\n1) **Текст**\n• [ссылка](test)"),
            "Текст ссылка"
        );
    }
}
