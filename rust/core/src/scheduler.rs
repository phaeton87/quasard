//! Transactions run on the existing sqlite3.Connection. In particular the job
//! snapshot, outbox and reschedule must never use independent connections.
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyDict, PyList},
};

#[pyfunction]
pub fn fire_due(
    store: &Bound<'_, PyAny>,
    now: f64,
    tz: &str,
    render: &Bound<'_, PyAny>,
    next_due: &Bound<'_, PyAny>,
    new_token: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let py = store.py();
    let db = store.getattr("db")?;
    let query = "SELECT * FROM jobs WHERE status='active' AND due<=? AND kind NOT IN ('action','condition','briefing','evening','weekly')";
    // Skip taking a write lock on every idle tick. Re-read after the lock.
    if db
        .call_method1("execute", (format!("{query} LIMIT 1"), (now,)))?
        .call_method0("fetchone")?
        .is_none()
    {
        return Ok(());
    }
    if !db.getattr("in_transaction")?.is_truthy()? {
        db.call_method1("execute", ("BEGIN IMMEDIATE",))?;
    }
    let rows = db
        .call_method1("execute", (query, (now,)))?
        .call_method0("fetchall")?;
    let loads = py.import("json")?.getattr("loads")?;
    for row in rows.try_iter()? {
        let job = py.get_type::<PyDict>().call1((row?,))?;
        let id = job.get_item("id")?.extract::<i64>()?;
        let mut device = job.get_item("device")?.extract::<String>()?;
        let kind = job.get_item("kind")?.extract::<String>()?;
        let (station, shared) = store
            .call_method1("household", (&device,))?
            .extract::<(String, bool)>()?;
        if shared && device != station {
            db.call_method1(
                "execute",
                ("UPDATE jobs SET device=? WHERE id=?", (&station, id)),
            )?;
            job.set_item("device", &station)?;
            device = station;
        }
        let text = render.call1((&job, now))?;
        let token = new_token.call1((24,))?;
        db.call_method1(
            "execute",
            (
                "INSERT INTO outbox(token,job_id,device,text,created,next_try) VALUES(?,?,?,?,?,?)",
                (token, id, device, text, now, now),
            ),
        )?;
        let recurrence = loads.call1((job.get_item("recurrence")?,))?;
        let status = if recurrence.is_truthy()? {
            match next_due.call1((job.get_item("due")?, recurrence, now, tz)) {
                Ok(future) => {
                    db.call_method1(
                        "execute",
                        ("UPDATE jobs SET due=? WHERE id=?", (future, id)),
                    )?;
                    continue;
                }
                Err(err) if err.is_instance_of::<PyValueError>(py) => {
                    py.import("logging")?.call_method1(
                        "warning",
                        ("Некорректное расписание у задачи #%s, завершаю", id),
                    )?;
                    "done"
                }
                Err(err) => return Err(err),
            }
        } else if matches!(kind.as_str(), "timer" | "alarm" | "pomodoro") {
            "ringing"
        } else {
            "notifying"
        };
        db.call_method1(
            "execute",
            ("UPDATE jobs SET status=? WHERE id=?", (status, id)),
        )?;
    }
    Ok(())
}

/// Return proposed updates only. The store compares the complete expected
/// snapshot under BEGIN IMMEDIATE before committing any part of a batch.
#[pyfunction(signature=(expected,now,action,delta=0.0,status="",exclude_id=None))]
pub fn timer_changes<'py>(
    expected: &Bound<'py, PyAny>,
    now: f64,
    action: &str,
    delta: f64,
    status: &str,
    exclude_id: Option<i64>,
) -> PyResult<Bound<'py, PyList>> {
    let py = expected.py();
    let changes = PyList::empty(py);
    for row in expected.try_iter()? {
        let job = row?;
        let current = job.get_item("status")?.extract::<String>()?;
        if Some(job.get_item("id")?.extract::<i64>()?) == exclude_id
            || (!status.is_empty() && status != current)
        {
            continue;
        }
        let vals = PyDict::new(py);
        let due = job.get_item("due")?.extract::<f64>()?;
        let remaining = job.get_item("remaining")?.extract::<f64>()?;
        match (action, current.as_str()) {
            ("pause", "active") if due > now => {
                vals.set_item("status", "paused")?;
                vals.set_item("remaining", due - now)?;
            }
            ("resume", "paused") if remaining > 0. => {
                vals.set_item("status", "active")?;
                vals.set_item("due", now + remaining)?;
            }
            ("shift", "paused") | ("shift", "active") if current == "paused" || due > now => {
                let before = if current == "paused" {
                    remaining
                } else {
                    due - now
                };
                let after = before + delta;
                if before <= 0. || !after.is_finite() || after <= 0. || after > 366. * 86400. {
                    return Err(PyValueError::new_err("invalid timer duration"));
                }
                vals.set_item("remaining", after)?;
                if current == "active" {
                    vals.set_item("due", due + delta)?;
                }
            }
            _ => continue,
        }
        changes.append((job, vals))?;
    }
    Ok(changes)
}

#[pyfunction]
pub fn mark_attempt(db: &Bound<'_, PyAny>, token: &str, now: f64) -> PyResult<()> {
    db.call_method1("execute",(
        "UPDATE outbox SET status='sent', attempts=attempts+1, next_try=?+max(30,min(180,20+length(text)/10.0)) WHERE token=? AND status IN ('pending','sent')",
        (now,token)))?;
    Ok(())
}

/// A playback receipt and the terminal state of a one-shot reminder belong
/// to the same commit. Replays, late receipts and other stations are no-ops.
#[pyfunction]
pub fn confirm_delivery<'py>(
    store: &Bound<'py, PyAny>,
    token: &str,
    device: &str,
    now: f64,
) -> PyResult<Option<Bound<'py, PyAny>>> {
    let db = store.getattr("db")?;
    let result = db.call_method1("execute", (
        "UPDATE outbox SET status='spoken',spoken=? WHERE token=? AND device=? AND status IN ('pending','sent')",
        (now,token,device)))?;
    if result.getattr("rowcount")?.extract::<i64>()? != 1 {
        return Ok(None);
    }
    let row = db
        .call_method1(
            "execute",
            (
                "SELECT * FROM outbox WHERE token=? AND device=?",
                (token, device),
            ),
        )?
        .call_method0("fetchone")?;
    if let Some(id) = row.get_item("job_id")?.extract::<Option<i64>>()? {
        // Respect the household mapping, including existing reminders owned
        // by a panel account. A recurring reminder remains active.
        let job = store.call_method1("job", (id, device))?;
        if !job.is_none()
            && job.get_item("kind")?.eq("reminder")?
            && job.get_item("status")?.eq("notifying")?
        {
            db.call_method1(
                "execute",
                (
                    "UPDATE jobs SET status='done' WHERE id=? AND device=? AND status='notifying'",
                    (id, job.get_item("device")?),
                ),
            )?;
            db.call_method1("execute", (
                "UPDATE outbox SET status='cancelled' WHERE job_id=? AND status IN ('pending','sent')",
                (id,)))?;
        }
    }
    Ok(Some(store.py().get_type::<PyDict>().call1((row,))?))
}

#[pyfunction]
pub fn pending<'py>(db: &Bound<'py, PyAny>, now: f64) -> PyResult<Bound<'py, PyList>> {
    let rows = db.call_method1("execute",(
        "SELECT o.* FROM outbox o LEFT JOIN jobs j ON j.id=o.job_id
         WHERE o.status IN ('pending','sent') AND o.next_try<=?
         ORDER BY CASE WHEN j.kind IN ('timer','alarm','pomodoro') THEN 0 ELSE 1 END,o.created LIMIT 20",
        (now,)))?;
    let result = PyList::empty(db.py());
    let dict = db.py().get_type::<PyDict>();
    for row in rows.try_iter()? {
        result.append(dict.call1((row?,))?)?;
    }
    Ok(result)
}

#[pyclass(frozen, module = "kolonka_native")]
pub struct DeliveryPolicy {
    #[pyo3(get)]
    urgent: bool,
    critical: bool,
    cooling_down: bool,
}

fn urgent_kind(kind: &str) -> bool {
    matches!(kind, "alarm" | "timer" | "pomodoro")
}

#[pymethods]
impl DeliveryPolicy {
    #[new]
    fn new(kind: &str, age: f64, attempts: u64, overdue: f64) -> Self {
        let critical = urgent_kind(kind);
        Self {
            urgent: critical && age > 10.,
            critical,
            cooling_down: attempts >= 5 && overdue < 300.,
        }
    }

    fn interrupt(&self, previous_kind: &str, same: bool) -> bool {
        self.urgent && !same && !urgent_kind(previous_kind)
    }

    fn decide(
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
