//! Rust handlers with dynamic bindings to the existing Python libraries.
// The uniform handler ABI keeps even unused scope/event arguments.
// Rust closures delimit early exits from try/finally and context managers.
// Preserve separate fall-through paths and the grouping of condition chains.
#![allow(unreachable_code, unused_variables, unused_parens)]
#![allow(
    clippy::redundant_closure_call,
    clippy::double_parens,
    clippy::collapsible_if
)]
use kolonka_interop::*;
mod assistant_panel;
mod chat;
mod taskboard;

pub fn run(module: &str, name: &str, s: Scope) -> PyResult<Value> {
    match module {
        "assistant_panel" => assistant_panel::run(name, s),
        "taskboard" => taskboard::run(name, s),
        "chat" => chat::run(name, s),
        _ => Err(unknown(name)),
    }
}
