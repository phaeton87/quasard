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
mod assistant;
mod assistant_calendar;
mod assistant_math;
mod assistant_plans;
mod cooking;
mod knowledge;
mod llm;
mod phrases;
mod spoken_dialogue;

pub fn run(module: &str, name: &str, s: Scope) -> PyResult<Value> {
    match module {
        "assistant" => assistant::run(name, s),
        "assistant_calendar" => assistant_calendar::run(name, s),
        "assistant_math" => assistant_math::run(name, s),
        "assistant_plans" => assistant_plans::run(name, s),
        "cooking" => cooking::run(name, s),
        "knowledge" => knowledge::run(name, s),
        "llm" => llm::run(name, s),
        "phrases" => phrases::run(name, s),
        "spoken_dialogue" => spoken_dialogue::run(name, s),
        _ => Err(unknown(name)),
    }
}
