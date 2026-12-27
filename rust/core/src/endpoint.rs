//! Endpoint policy for Silero or the RMS fallback. Silence is measured in PCM
//! windows, independent of packet sizes, network delay and wall clock time.
use pyo3::prelude::*;

#[pyclass(module = "kolonka_native")]
#[derive(Default)]
pub struct Endpoint {
    run: u8,
    silence: usize,
    #[pyo3(get)]
    started: bool,
}

#[pymethods]
impl Endpoint {
    #[new]
    fn new() -> Self {
        Self::default()
    }

    fn feed(&mut self, flags: Vec<bool>, skip: usize) -> bool {
        for voiced in flags.into_iter().skip(skip) {
            if voiced {
                self.silence = 0;
                self.run = self.run.saturating_add(1);
                self.started |= self.run >= 3;
            } else {
                self.run = 0;
                self.silence += 1;
            }
        }
        self.started
    }

    fn finished(&self, duration: usize, max_ms: usize, timeout_ms: usize, need: usize) -> bool {
        duration >= max_ms
            || if self.started {
                // With a sub-window threshold the Python tail is flags[-0:],
                // which always includes the speech that started this utterance.
                need != 0 && self.silence >= need
            } else {
                duration >= timeout_ms
            }
    }
}

#[pyfunction]
pub fn last_voice(flags: Vec<bool>, start: usize, hints: Vec<bool>) -> Option<usize> {
    (start..flags.len())
        .rev()
        .find(|&i| flags[i] || hints.get(i - start) == Some(&true))
}

/// Merge padded speech windows with bounded pauses into a list of PCM slices.
/// Preserve the partial final window only if the last full one is retained as speech.
#[pyfunction]
pub fn speech_ranges(
    mut flags: Vec<bool>,
    start: usize,
    hints: Vec<bool>,
    pad: usize,
    gap: usize,
    win: usize,
    samples: usize,
) -> Vec<(usize, usize)> {
    if !flags.iter().any(|f| *f) {
        return vec![(0, samples)];
    }
    for (flag, hint) in flags.iter_mut().skip(start).zip(hints) {
        *flag |= hint;
    }
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut begin = 0;
    let mut end: usize = 0;
    for (i, &voice) in flags.iter().enumerate() {
        if !voice {
            continue;
        }
        let next = i.saturating_sub(pad);
        if next > end.saturating_add(gap) {
            ranges.push((begin, end + gap));
            begin = next;
        }
        end = (i + 1).saturating_add(pad).min(flags.len());
    }
    let partial = end == flags.len();
    ranges.push((begin, end.saturating_add(gap).min(flags.len())));
    for range in &mut ranges {
        range.0 = range.0.saturating_mul(win).min(samples);
        range.1 = range.1.saturating_mul(win).min(samples);
    }
    if partial && let Some(r) = ranges.last_mut() {
        r.1 = samples;
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wake_and_endpoint_cross_packets() {
        let mut e = Endpoint::new();
        assert!(!e.feed(vec![true; 5], 4));
        assert!(e.feed(vec![true, true, false], 0));
        assert!(!e.finished(128, 1000, 200, 2));
        e.feed(vec![false], 0);
        assert!(e.finished(160, 1000, 200, 2));
        assert!(Endpoint::new().finished(224, 1000, 200, 2));
    }

    #[test]
    fn compare_all_short_utterances_to_window_mask() {
        for pattern in 1..1024 {
            let flags: Vec<_> = (0..10).map(|i| pattern & (1 << i) != 0).collect();
            for pad in 1..4 {
                let mut gap = 0;
                let mut expected = vec![];
                for i in 0usize..10 {
                    let keep = flags[i.saturating_sub(pad)..(i + pad + 1).min(10)]
                        .iter()
                        .any(|f| *f);
                    gap = if keep { 0 } else { gap + 1 };
                    if gap <= 2 {
                        expected.extend(i * 2..i * 2 + 2);
                    }
                    if i == 9 && keep {
                        expected.push(20);
                    }
                }
                let actual: Vec<_> = speech_ranges(flags.clone(), 0, vec![], pad, 2, 2, 21)
                    .into_iter()
                    .flat_map(|(a, b)| a..b)
                    .collect();
                assert_eq!(expected, actual, "{pattern} {pad}");
            }
        }
    }
}
