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
mod emby;
mod emby_commands;
mod emby_plan;
mod lotok;
mod maintenance;
mod media_choices;
mod media_followup;
mod music;
mod music_zgpd;
mod samsung_tv;
mod torrmon;
mod vacuum;
mod webtools;

pub fn run(module: &str, name: &str, s: Scope) -> PyResult<Value> {
    match module {
        "emby" => emby::run(name, s),
        "emby_commands" => emby_commands::run(name, s),
        "emby_plan" => emby_plan::run(name, s),
        "media_choices" => media_choices::run(name, s),
        "media_followup" => media_followup::run(name, s),
        "music" => music::run(name, s),
        "music_zgpd" => music_zgpd::run(name, s),
        "samsung_tv" => samsung_tv::run(name, s),
        "lotok" => lotok::run(name, s),
        "maintenance" => maintenance::run(name, s),
        "torrmon" => torrmon::run(name, s),
        "vacuum" => vacuum::run(name, s),
        "webtools" => webtools::run(name, s),
        _ => Err(unknown(name)),
    }
}
