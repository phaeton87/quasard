//! Cooperatively drive Rust futures from ASGI. A pending future hands exactly
//! one awaitable or one stream item to the owning task. The next poll carries
//! its result, including cancellation and GeneratorExit. There is no second
//! event loop, worker pool, background queue or detached Python task.
use super::{Body, Value, error, finish};
use pyo3::{exceptions::PyRuntimeError, prelude::*};
use std::{
    future::poll_fn,
    pin::Pin,
    sync::{Arc, Mutex},
    task::{Context, Poll, Waker},
};

#[derive(Default)]
struct Exchange {
    outgoing: Option<(u8, Value)>,
    incoming: Option<PyResult<Value>>,
}
#[derive(Clone, Default)]
pub struct Events(Arc<Mutex<Exchange>>);
impl Events {
    async fn exchange(&self, kind: u8, item: Value) -> PyResult<Value> {
        let mut first = Some(item);
        poll_fn(move |_| {
            let mut state = self.0.lock().expect("task mailbox");
            if let Some(value) = first.take() {
                state.outgoing = Some((kind, value));
                Poll::Pending
            } else {
                Poll::Ready(state.incoming.take().expect("resume without result"))
            }
        })
        .await
    }
    pub async fn wait(&self, item: Value) -> PyResult<Value> {
        self.exchange(1, item).await
    }
    pub async fn emit(&self, item: Value) -> PyResult<Value> {
        self.exchange(2, item).await
    }
}
type Job = Pin<Box<dyn Future<Output = Body> + Send + Sync>>;

#[pyclass]
struct Task {
    job: Option<Job>,
    events: Events,
}
#[pymethods]
impl Task {
    #[pyo3(signature=(value, failure=None))]
    fn step(&mut self, value: Py<PyAny>, failure: Option<Py<PyAny>>) -> PyResult<(u8, Py<PyAny>)> {
        let mut job = self
            .job
            .take()
            .ok_or_else(|| PyRuntimeError::new_err("task already completed"))?;
        let incoming = match failure {
            Some(e) => Err(error(Value(e))),
            None => Ok(Value(value)),
        };
        self.events.0.lock().expect("task mailbox").incoming = Some(incoming);
        match job.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(result) => Ok((0, finish(result)?.0)),
            Poll::Pending => {
                self.job = Some(job);
                let (kind, item) = self
                    .events
                    .0
                    .lock()
                    .expect("task mailbox")
                    .outgoing
                    .take()
                    .ok_or_else(|| PyRuntimeError::new_err("task suspended without a request"))?;
                Ok((kind, item.0))
            }
        }
    }
}
pub fn task<F: Future<Output = Body> + Send + Sync + 'static>(
    events: Events,
    job: F,
) -> PyResult<Value> {
    Python::attach(|py| {
        Ok(Value(
            Py::new(
                py,
                Task {
                    job: Some(Box::pin(job)),
                    events,
                },
            )?
            .into_any(),
        ))
    })
}
