//! Per-connection state. Decisions are synchronous; only the bridge performs I/O.
use std::collections::VecDeque;

#[derive(Default)]
pub struct Receipts {
    recent: VecDeque<(String, String)>,
}

impl Receipts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn remember(&mut self, session: &str, keys: Vec<String>) {
        for key in keys {
            if key.is_empty() {
                continue;
            }
            if self.recent.len() == 64 {
                self.recent.pop_front();
            }
            self.recent.push_back((session.into(), key));
        }
    }

    pub fn contains(&self, identity: (String, String)) -> bool {
        self.recent.contains(&identity)
    }
}

/// Preserve the original 16-bit sample representation and the 8 kHz stride.
pub fn speaker_female(data: &[u8], threshold: f64) -> bool {
    let low: Vec<i64> = data
        .as_chunks::<2>()
        .0
        .iter()
        .step_by(2)
        .map(|s| i16::from_le_bytes(*s) as i64)
        .collect();
    if low.len() < 4096 {
        return false;
    }
    let mut energy = 0;
    let mut start = 0;
    for pos in (0..low.len() - 2048).step_by(1024) {
        let e = low[pos..pos + 2048].iter().map(|v| v * v).sum::<i64>();
        if e > energy {
            energy = e;
            start = pos;
        }
    }
    if energy < 4_000_000 {
        return false;
    }
    let w = &low[start..start + 2048];
    let (mut peak, mut period) = (0, 0);
    for lag in 31..=100 {
        let correlation = w.iter().zip(&w[lag..]).map(|(x, y)| x * y).sum::<i64>();
        if correlation > peak {
            peak = correlation;
            period = lag;
        }
    }
    period != 0 && peak as f64 / energy as f64 >= 0.3 && 8000.0 / period as f64 >= threshold
}

pub fn stream_transition(
    finalized: bool,
    action: Option<i32>,
    reason: Option<i32>,
) -> &'static str {
    match (finalized, action, reason) {
        (false, Some(2), _) => "spotter",
        (true, Some(0), _) => "remove",
        (false, Some(0), Some(7)) => "cancel",
        (false, Some(0), Some(8)) => "no_speech",
        (false, Some(0), _) => "final",
        _ => "ignore",
    }
}

pub fn host_path<'a>(host: &'a str, path: &'a str) -> (&'a str, Option<String>) {
    let mut parts = path.splitn(3, '/');
    parts.next();
    if let Some(prefix) = parts.next()
        && [".net", ".ru", ".com"].iter().any(|s| prefix.ends_with(s))
    {
        return (
            prefix,
            Some(format!("/{}", parts.next().unwrap_or_default())),
        );
    }
    (host.split(':').next().unwrap_or_default(), None)
}

// Keep the serialized bytes so concurrent subscribers and reconnecting Android
// clients read the same sequence without re-encoding a partial response.
#[derive(Default)]
pub struct ChatFrames {
    data: Vec<(bool, Vec<u8>)>,
}

impl ChatFrames {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn append(&mut self, event: &str) -> Result<(), String> {
        let err = |_| "invalid chat event".to_owned();
        let mut item: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(event).map_err(err)?;
        let delta = item
            .get("type")
            .and_then(|t| t.as_str())
            .ok_or_else(|| "missing type".to_owned())?
            == "delta";
        if delta && self.data.len() >= 32768 {
            return Err("Ответ слишком длинный".to_owned());
        }
        item.insert("seq".to_owned(), (self.data.len() + 1).into());
        let mut buf = serde_json::to_vec(&item).map_err(err)?;
        buf.push(b'\n');
        self.data.push((delta, buf));
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    pub fn read(&self, position: usize) -> Option<(bool, &[u8])> {
        self.data
            .get(position)
            .map(|(delta, bytes)| (*delta, bytes.as_slice()))
    }
    pub fn clear(&mut self) {
        self.data.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_turn_cannot_restart() {
        assert_eq!(stream_transition(false, Some(0), Some(7)), "cancel");
        assert_eq!(stream_transition(true, Some(0), None), "remove");
        assert_eq!(stream_transition(true, Some(2), None), "ignore");
    }
    #[test]
    fn bounded_history_scoped_to_connection() {
        let mut r = Receipts::default();
        r.remember("one", (0..65).map(|i| i.to_string()).collect());
        assert!(!r.contains(("one".into(), "0".into())));
        assert!(r.contains(("one".into(), "1".into())));
        assert!(!r.contains(("two".into(), "1".into())));
    }
}
