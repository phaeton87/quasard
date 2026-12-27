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
mod agenda;
mod assistant_store;
mod auto_dialogue;
mod auto_extract;
mod auto_relevance;
mod auto_store;
mod draft_edits;
mod memory;
mod memory_edits;
mod memory_recall;
mod shopping;
mod task_dialogue;
mod task_status;
mod todos;

pub fn run(module: &str, name: &str, s: Scope) -> PyResult<Value> {
    match module {
        "assistant_store" => assistant_store::run(name, s),
        "agenda" => agenda::run(name, s),
        "memory" => memory::run(name, s),
        "memory_edits" => memory_edits::run(name, s),
        "memory_recall" => memory_recall::run(name, s),
        "auto_dialogue" => auto_dialogue::run(name, s),
        "auto_extract" => auto_extract::run(name, s),
        "auto_store" => auto_store::run(name, s),
        "auto_relevance" => auto_relevance::run(name, s),
        "draft_edits" => draft_edits::run(name, s),
        "task_dialogue" => task_dialogue::run(name, s),
        "task_status" => task_status::run(name, s),
        "shopping" => shopping::run(name, s),
        "todos" => todos::run(name, s),
        _ => Err(unknown(name)),
    }
}
