//! Scheduling decisions. Persistence is responsible for rechecking the batch
//! snapshot and recording the job and its outbox row in a single transaction.

#[derive(Debug, Default, PartialEq)]
pub struct TimerChange {
    pub status: Option<&'static str>,
    pub due: Option<f64>,
    pub remaining: Option<f64>,
}

pub fn timer_change(
    action: &str,
    current: &str,
    now: f64,
    due: f64,
    remaining: f64,
    delta: f64,
) -> Result<Option<TimerChange>, &'static str> {
    let mut change = TimerChange::default();
    match (action, current) {
        ("pause", "active") if due > now => {
            change.status = Some("paused");
            change.remaining = Some(due - now);
        }
        ("resume", "paused") if remaining > 0. => {
            change.status = Some("active");
            change.due = Some(now + remaining);
        }
        ("shift", "paused" | "active") if current == "paused" || due > now => {
            let before = if current == "paused" {
                remaining
            } else {
                due - now
            };
            let after = before + delta;
            if before <= 0. || !after.is_finite() || after <= 0. || after > 366. * 86400. {
                return Err("invalid timer duration");
            }
            change.remaining = Some(after);
            if current == "active" {
                change.due = Some(due + delta);
            }
        }
        _ => return Ok(None),
    }
    Ok(Some(change))
}

pub fn one_shot_status(kind: &str) -> &'static str {
    if urgent_kind(kind) {
        "ringing"
    } else {
        "notifying"
    }
}

#[test]
fn changes_are_sparse_and_bounded() {
    assert_eq!(
        timer_change("pause", "active", 12., 24., 0., 0.).unwrap(),
        Some(TimerChange {
            remaining: Some(12.),
            status: Some("paused"),
            due: None
        })
    );
    assert_eq!(
        timer_change("resume", "paused", 15., 24., 12., 0.).unwrap(),
        Some(TimerChange {
            due: Some(27.),
            status: Some("active"),
            remaining: None
        })
    );
    assert_eq!(
        timer_change("shift", "active", 20., 19., 0., 5.).unwrap(),
        None
    );
    for delta in [f64::NAN, f64::INFINITY, 366. * 86400., -3.] {
        assert!(timer_change("shift", "paused", 20., 0., 3., delta).is_err());
    }
    assert_eq!(one_shot_status("alarm"), "ringing");
    assert_eq!(one_shot_status("reminder"), "notifying");
}

pub struct DeliveryPolicy {
    pub urgent: bool,
    critical: bool,
    cooling_down: bool,
}

fn urgent_kind(kind: &str) -> bool {
    matches!(kind, "alarm" | "timer" | "pomodoro")
}

impl DeliveryPolicy {
    pub fn new(kind: &str, age: f64, attempts: u64, overdue: f64) -> Self {
        let critical = urgent_kind(kind);
        Self {
            urgent: critical && age > 10.,
            critical,
            cooling_down: attempts >= 5 && overdue < 300.,
        }
    }

    pub fn interrupt(&self, previous_kind: &str, same: bool) -> bool {
        self.urgent && !same && !urgent_kind(previous_kind)
    }

    pub fn decide(
        &self,
        quiet: bool,
        online: bool,
        busy: bool,
        playing: bool,
        defers: usize,
    ) -> &'static str {
        if !online || self.cooling_down || (quiet && !self.critical) || (busy && !self.urgent) {
            "wait"
        } else if !self.critical && playing && defers < 2 {
            "defer"
        } else {
            "send"
        }
    }
}

#[test]
fn delivery_priorities() {
    let ordinary = DeliveryPolicy::new("reminder", 100., 0, 0.);
    assert_eq!(ordinary.decide(false, true, false, true, 1), "defer");
    assert_eq!(ordinary.decide(false, true, false, true, 2), "send");
    assert_eq!(ordinary.decide(true, true, false, false, 0), "wait");
    let alarm = DeliveryPolicy::new("alarm", 10.01, 0, 0.);
    assert!(alarm.interrupt("reminder", false));
    assert!(!alarm.interrupt("alarm", false));
    assert!(!alarm.interrupt("reminder", true));
    assert_eq!(alarm.decide(true, true, true, true, 0), "send");
    assert_eq!(
        DeliveryPolicy::new("timer", 10., 0, 0.).decide(false, true, true, false, 0),
        "wait"
    );
    assert_eq!(
        DeliveryPolicy::new("timer", 40., 5, 299.).decide(false, true, false, false, 0),
        "wait"
    );
}
