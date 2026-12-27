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
mod assistant_time;
mod command_chain;
mod command_plan;
mod intents;
mod scenario_parse;
mod schedule_followup;
mod spoken_requests;
mod spoken_time;
mod timer_controls;
mod timer_speech;
mod voice_intent;
mod voice_repairs;

pub fn run(module: &str, name: &str, s: Scope) -> PyResult<Value> {
    match module {
        "assistant_time" => assistant_time::run(name, s),
        "scenario_parse" => scenario_parse::run(name, s),
        "command_chain" => command_chain::run(name, s),
        "command_plan" => command_plan::run(name, s),
        "intents" => intents::run(name, s),
        "voice_intent" => voice_intent::run(name, s),
        "voice_repairs" => voice_repairs::run(name, s),
        "spoken_requests" => spoken_requests::run(name, s),
        "spoken_time" => spoken_time::run(name, s),
        "timer_controls" => timer_controls::run(name, s),
        "timer_speech" => timer_speech::run(name, s),
        "schedule_followup" => schedule_followup::run(name, s),
        _ => Err(unknown(name)),
    }
}
