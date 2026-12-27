use kolonka_interop::{Scope, unknown};
use pyo3::prelude::*;
#[pyfunction]
#[pyo3(signature=(name,namespace,local,captures=None))]
pub fn run(
    name: &str,
    namespace: Py<PyAny>,
    local: Py<PyAny>,
    captures: Option<Vec<Py<PyAny>>>,
) -> PyResult<Py<PyAny>> {
    let s = Scope::new(namespace, local, captures.unwrap_or_default());
    let module = name.split_once('.').ok_or_else(|| unknown(name))?.0;
    let result = match module {
        "__main__" | "app" | "transport" | "config" | "http_api" | "store" | "protocol"
        | "aliceapi" | "audio" | "asr" | "asr_weights" | "overlap" | "quiet_speech"
        | "uniproxy" | "tts" | "station_cli" | "qwen_warmup" | "wake_listener"
        | "tts_silero_server" | "vacuum_service" => kolonka_bridge::run(module, name, s),
        "assistant_panel" | "taskboard" | "chat" => kolonka_panel::run(module, name, s),
        "assistant" | "assistant_calendar" | "assistant_math" | "assistant_plans" | "cooking"
        | "knowledge" | "llm" | "phrases" | "spoken_dialogue" => {
            kolonka_dialogue::run(module, name, s)
        }
        "emby" | "emby_commands" | "emby_plan" | "media_choices" | "media_followup" | "music"
        | "music_zgpd" | "samsung_tv" | "lotok" | "maintenance" | "torrmon" | "vacuum"
        | "webtools" => kolonka_media::run(module, name, s),
        "assistant_store" | "agenda" | "memory" | "memory_edits" | "memory_recall"
        | "auto_dialogue" | "auto_extract" | "auto_store" | "auto_relevance" | "draft_edits"
        | "task_dialogue" | "task_status" | "shopping" | "todos" => {
            kolonka_memory::run(module, name, s)
        }
        "assistant_time" | "scenario_parse" | "command_chain" | "command_plan" | "intents"
        | "voice_intent" | "voice_repairs" | "spoken_requests" | "spoken_time"
        | "timer_controls" | "timer_speech" | "schedule_followup" => {
            kolonka_language::run(module, name, s)
        }
        _ => Err(unknown(name)),
    };
    Ok(result?.0)
}
