//! Owned handles for the scientific stack, ASGI and sqlite3. Only borrow a
//! Python object while attached. In particular, never retain a GIL guard
//! across an await or move the event loop's Python tasks to a worker thread.
mod task;
pub use pyo3::{PyErr, PyResult};
use pyo3::{
    exceptions::{PyNameError, PyRuntimeError, PyStopAsyncIteration, PyValueError},
    prelude::*,
    types::{PyBytes, PyDict, PyIterator, PyList, PySet, PyTuple},
};
pub use task::*;

pub struct Value(pub Py<PyAny>);
impl Clone for Value {
    fn clone(&self) -> Self {
        Python::attach(|py| Self(self.0.clone_ref(py)))
    }
}
pub fn none() -> Value {
    Python::attach(|py| Value(py.None()))
}
pub fn bytes(val: &[u8]) -> Value {
    Python::attach(|py| Value(PyBytes::new(py, val).into_any().unbind()))
}
pub fn v<T: for<'a> IntoPyObject<'a>>(x: T) -> Value {
    use pyo3::IntoPyObjectExt;
    Python::attach(|py| Value(x.into_py_any(py).expect("primitive conversion")))
}
pub fn list(items: Vec<Value>) -> PyResult<Value> {
    Python::attach(|py| {
        Ok(Value(
            PyList::new(py, items.into_iter().map(|v| v.0))?
                .into_any()
                .unbind(),
        ))
    })
}
pub fn tuple(items: Vec<Value>) -> PyResult<Value> {
    Python::attach(|py| {
        Ok(Value(
            PyTuple::new(py, items.into_iter().map(|v| v.0))?
                .into_any()
                .unbind(),
        ))
    })
}
pub fn set(items: Vec<Value>) -> PyResult<Value> {
    Python::attach(|py| {
        let result = PySet::empty(py)?;
        for item in items {
            result.add(item.0)?;
        }
        Ok(Value(result.into_any().unbind()))
    })
}
pub fn dict(entries: Vec<(Value, Value)>) -> PyResult<Value> {
    Python::attach(|py| {
        let result = PyDict::new(py);
        for (k, val) in entries {
            result.set_item(k.0, val.0)?;
        }
        Ok(Value(result.into_any().unbind()))
    })
}
pub fn builtin(name: &str) -> PyResult<Value> {
    Python::attach(|py| Ok(Value(py.import("builtins")?.getattr(name)?.unbind())))
}
pub fn error(err: Value) -> PyErr {
    Python::attach(|py| PyErr::from_value(err.0.into_bound(py)))
}
pub fn caused(err: PyErr, by: Value) -> PyErr {
    Python::attach(|py| err.set_cause(py, (!by.0.is_none(py)).then(|| error(by))));
    err
}
pub fn exception(e: &PyErr) -> Value {
    Python::attach(|py| Value(e.value(py).clone().into_any().unbind()))
}
pub fn matches(e: &PyErr, class: Value) -> bool {
    Python::attach(|py| e.matches(py, class.0.bind(py)).unwrap_or(false))
}
pub fn exit_args<T>(r: &PyResult<T>) -> Vec<Value> {
    match r {
        Ok(_) => vec![none(), none(), none()],
        Err(e) => Python::attach(|py| {
            vec![
                Value(e.get_type(py).into_any().unbind()),
                exception(e),
                e.traceback(py)
                    .map_or_else(none, |tb| Value(tb.into_any().unbind())),
            ]
        }),
    }
}
pub fn op(name: &str, args: Vec<Value>) -> PyResult<Value> {
    Python::attach(|py| Value(py.import("operator")?.getattr(name)?.unbind()).call(args))
}
pub fn combine(fields: Vec<Value>) -> PyResult<Value> {
    v("").m("join", vec![list(fields)?])
}
pub fn format_field(val: Value, conversion: &str, spec: Value) -> PyResult<Value> {
    let value = if conversion.is_empty() {
        val
    } else {
        builtin(conversion)?.call(vec![val])?
    };
    builtin("format")?.call(vec![value, spec])
}
pub fn slice(start: Value, end: Value, step: Value) -> PyResult<Value> {
    builtin("slice")?.call(vec![start, end, step])
}
pub struct Items(Py<PyIterator>);
impl Iterator for Items {
    type Item = PyResult<Value>;
    fn next(&mut self) -> Option<Self::Item> {
        Python::attach(|py| {
            self.0
                .bind(py)
                .clone()
                .next()
                .map(|item| item.map(|v| Value(v.unbind())))
        })
    }
}
impl Value {
    pub fn items(&self) -> PyResult<Items> {
        Python::attach(|py| Ok(Items(self.0.bind(py).try_iter()?.unbind())))
    }
    pub fn string_value(&self) -> Option<String> {
        Python::attach(|py| self.0.extract::<String>(py).ok())
    }
    pub fn byte_vec(&self) -> PyResult<Vec<u8>> {
        Python::attach(|py| Ok(self.0.bind(py).cast::<PyBytes>()?.as_bytes().to_vec()))
    }
    pub fn truth(&self) -> PyResult<bool> {
        Python::attach(|py| self.0.bind(py).is_truthy())
    }
    pub fn is(&self, other: Value) -> bool {
        self.0.as_ptr() == other.0.as_ptr()
    }
    pub fn has(&self, key: Value) -> PyResult<bool> {
        Python::attach(|py| self.0.bind(py).contains(key.0))
    }
    pub fn attr(&self, name: &str) -> PyResult<Value> {
        Python::attach(|py| Ok(Value(self.0.bind(py).getattr(name)?.unbind())))
    }
    pub fn field(&self, name: &str, value: Value) -> PyResult<()> {
        Python::attach(|py| self.0.bind(py).setattr(name, value.0))
    }
    pub fn at(&self, key: Value) -> PyResult<Value> {
        Python::attach(|py| Ok(Value(self.0.bind(py).get_item(key.0)?.unbind())))
    }
    pub fn put(&self, key: Value, value: Value) -> PyResult<()> {
        Python::attach(|py| self.0.bind(py).set_item(key.0, value.0))
    }
    pub fn remove(&self, key: Value) -> PyResult<()> {
        Python::attach(|py| self.0.bind(py).del_item(key.0))
    }
    pub fn call(&self, args: Vec<Value>) -> PyResult<Value> {
        self.kw(args, vec![])
    }
    pub fn kw(&self, args: Vec<Value>, named: Vec<(&str, Value)>) -> PyResult<Value> {
        Python::attach(|py| {
            let kwargs = if named.is_empty() {
                None
            } else {
                let d = PyDict::new(py);
                for (name, val) in named {
                    if name.is_empty() {
                        for entry in val.m("items", vec![])?.items()? {
                            let [k, v] = entry?.unpack()?;
                            insert_kw(&d, k, v)?;
                        }
                    } else {
                        insert_kw(&d, v(name), val)?;
                    }
                }
                Some(d)
            };
            let f = self.0.bind(py);
            if args.is_empty() && kwargs.is_none() {
                return Ok(Value(f.call0()?.unbind()));
            }
            let positional = PyTuple::new(py, args.into_iter().map(|v| v.0))?;
            Ok(Value(f.call(positional, kwargs.as_ref())?.unbind()))
        })
    }
    pub fn m(&self, name: &str, args: Vec<Value>) -> PyResult<Value> {
        self.attr(name)?.call(args)
    }
    pub fn unpack<const N: usize>(&self) -> PyResult<[Value; N]> {
        let parts = self.items()?.take(N + 1).collect::<PyResult<Vec<_>>>()?;
        parts
            .try_into()
            .map_err(|_| PyValueError::new_err(format!("expected {N} values")))
    }
    pub async fn next_async(&self, io: &Events) -> PyResult<Option<Value>> {
        let next = builtin("anext")?.call(vec![self.clone()]);
        let result = match next {
            Ok(job) => io.wait(job).await,
            Err(e) => Err(e),
        };
        match result {
            Ok(value) => Ok(Some(value)),
            Err(e) if Python::attach(|py| e.is_instance_of::<PyStopAsyncIteration>(py)) => Ok(None),
            Err(e) => Err(e),
        }
    }
}
fn insert_kw(d: &Bound<'_, PyDict>, k: Value, val: Value) -> PyResult<()> {
    if d.contains(&k.0)? {
        return Err(pyo3::exceptions::PyTypeError::new_err(
            "duplicate keyword argument",
        ));
    }
    d.set_item(k.0, val.0)
}
pub enum Flow {
    Next,
    Return(Value),
    Break,
    Continue,
}
pub type Body = PyResult<Flow>;
pub fn finish(result: Body) -> PyResult<Value> {
    match result? {
        Flow::Next => Ok(none()),
        Flow::Return(v) => Ok(v),
        _ => Err(PyRuntimeError::new_err("loop control outside loop")),
    }
}
/// Dictionary scopes keep Python callbacks, dependency injection and the model
/// libraries on their original objects. Nested handlers share their captures.
#[derive(Clone)]
pub struct Scope {
    module: Value,
    locals: Value,
    parents: Vec<Value>,
}
impl Scope {
    pub fn new(module: Py<PyAny>, locals: Py<PyAny>, captures: Vec<Py<PyAny>>) -> Self {
        Self {
            module: Value(module),
            locals: Value(locals),
            parents: captures.into_iter().map(Value).collect(),
        }
    }
    pub fn captures(&self) -> PyResult<Value> {
        let mut chain = self.parents.clone();
        chain.push(self.locals.clone());
        tuple(chain)
    }
    pub fn child(&self) -> PyResult<Self> {
        let mut parents = self.parents.clone();
        parents.push(self.locals.clone());
        Ok(Self {
            module: self.module.clone(),
            locals: dict(vec![])?,
            parents,
        })
    }
    pub fn get(&self, key: &str) -> PyResult<Value> {
        Python::attach(|py| {
            for scope in std::iter::once(&self.locals)
                .chain(self.parents.iter().rev())
                .chain(std::iter::once(&self.module))
            {
                if let Some(x) = scope.0.bind(py).cast::<PyDict>()?.get_item(key)? {
                    return Ok(Value(x.unbind()));
                }
            }
            builtin(key).map_err(|_| PyNameError::new_err(key.to_owned()))
        })
    }
    pub fn set(&self, key: &str, value: Value) -> PyResult<()> {
        Python::attach(|py| self.locals.0.bind(py).set_item(key, value.0))
    }
    pub fn bind(&self, key: &str, value: Value) -> PyResult<Value> {
        self.set(key, value.clone())?;
        Ok(value)
    }
    pub fn global(&self, key: &str, value: Value) -> PyResult<()> {
        self.module.put(v(key), value)
    }
    pub fn outer(&self, key: &str, value: Value) -> PyResult<()> {
        for scope in self.parents.iter().rev() {
            if scope.has(v(key))? {
                return scope.put(v(key), value);
            }
        }
        Err(PyNameError::new_err(key.to_owned()))
    }
    pub fn import(&self, name: &str, level: i32, from: &str) -> PyResult<Value> {
        let members = if from.is_empty() {
            tuple(vec![])?
        } else {
            tuple(vec![v(from)])?
        };
        let m = builtin("__import__")?.call(vec![
            v(name),
            self.module.clone(),
            self.locals.clone(),
            members,
            v(level),
        ])?;
        if from.is_empty() || from == "*" {
            Ok(m)
        } else {
            m.attr(from)
        }
    }
}

pub fn unknown(name: &str) -> PyErr {
    PyNameError::new_err(format!("unknown Rust handler {name}"))
}
pub fn blocking<T: Send>(run: impl FnOnce() -> std::io::Result<T> + Send) -> PyResult<T> {
    Python::attach(|py| py.detach(run)).map_err(PyErr::from)
}
