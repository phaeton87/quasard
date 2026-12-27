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
mod __main__;
mod aliceapi;
mod app;
mod asr;
mod asr_weights;
mod audio;
mod config;
mod http_api;
mod local_asr;
mod overlap;
mod protocol;
mod quiet_speech;
mod qwen_warmup;
mod station_cli;
mod store;
mod transport;
mod tts;
mod tts_silero_server;
mod uniproxy;
mod vacuum_service;
mod wake_listener;

pub fn run(module: &str, name: &str, s: Scope) -> PyResult<Value> {
    match module {
        "__main__" => __main__::run(name, s),
        "app" => app::run(name, s),
        "transport" => transport::run(name, s),
        "config" => config::run(name, s),
        "http_api" => http_api::run(name, s),
        "store" => store::run(name, s),
        "protocol" => protocol::run(name, s),
        "aliceapi" => aliceapi::run(name, s),
        "audio" => audio::run(name, s),
        "asr" => asr::run(name, s),
        "asr_weights" => asr_weights::run(name, s),
        "overlap" => overlap::run(name, s),
        "quiet_speech" => quiet_speech::run(name, s),
        "uniproxy" => uniproxy::run(name, s),
        "tts" => tts::run(name, s),
        "station_cli" => station_cli::run(name, s),
        "qwen_warmup" => qwen_warmup::run(name, s),
        "wake_listener" => wake_listener::run(name, s),
        "tts_silero_server" => tts_silero_server::run(name, s),
        "vacuum_service" => vacuum_service::run(name, s),
        _ => Err(unknown(name)),
    }
}
