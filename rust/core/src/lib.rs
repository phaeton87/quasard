//! Python compatibility surface for incremental replacement of the running bridge.
mod audio;
mod calendar;
mod commands;
mod devices;
mod dialog;
mod endpoint;
mod events;
mod handlers;
mod media;
mod scheduler;
mod session;
mod wire;

use pyo3::prelude::*;

#[pymodule]
fn kolonka_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("API_VERSION", 1)?;
    m.add_function(wrap_pyfunction!(handlers::run, m)?)?;
    m.add_class::<audio::OggDemuxer>()?;
    m.add_function(wrap_pyfunction!(audio::split_ogg_pages, m)?)?;
    m.add_function(wrap_pyfunction!(audio::frame_stream, m)?)?;
    m.add_function(wrap_pyfunction!(audio::parse_stream_frame, m)?)?;
    m.add_function(wrap_pyfunction!(wire::decode, m)?)?;
    m.add_function(wrap_pyfunction!(wire::encode, m)?)?;
    m.add_class::<endpoint::Endpoint>()?;
    m.add_class::<dialog::SentenceSplitter>()?;
    m.add_function(wrap_pyfunction!(dialog::clean_for_speech, m)?)?;
    m.add_function(wrap_pyfunction!(endpoint::last_voice, m)?)?;
    m.add_function(wrap_pyfunction!(endpoint::speech_ranges, m)?)?;
    m.add_function(wrap_pyfunction!(events::from_station, m)?)?;
    m.add_function(wrap_pyfunction!(events::to_station, m)?)?;
    m.add_class::<commands::Numbers>()?;
    m.add_class::<commands::ScenarioRules>()?;
    m.add_function(wrap_pyfunction!(commands::duration, m)?)?;
    m.add_function(wrap_pyfunction!(commands::interval, m)?)?;
    m.add_class::<calendar::Calendar>()?;
    m.add_class::<devices::Vacuum>()?;
    m.add_class::<devices::Commands>()?;
    m.add_class::<media::MusicRules>()?;
    m.add_function(wrap_pyfunction!(devices::title_stems, m)?)?;
    m.add_function(wrap_pyfunction!(devices::lotok, m)?)?;
    m.add_function(wrap_pyfunction!(devices::result_phrase, m)?)?;
    m.add_function(wrap_pyfunction!(devices::focus_deadline, m)?)?;
    m.add_function(wrap_pyfunction!(devices::music_score, m)?)?;
    m.add_function(wrap_pyfunction!(scheduler::fire_due, m)?)?;
    m.add_class::<scheduler::DeliveryPolicy>()?;
    m.add_function(wrap_pyfunction!(scheduler::pending, m)?)?;
    m.add_function(wrap_pyfunction!(scheduler::confirm_delivery, m)?)?;
    m.add_function(wrap_pyfunction!(scheduler::timer_changes, m)?)?;
    m.add_function(wrap_pyfunction!(scheduler::mark_attempt, m)?)?;
    m.add_class::<session::Receipts>()?;
    m.add_class::<session::ChatFrames>()?;
    m.add_function(wrap_pyfunction!(session::speaker_female, m)?)?;
    m.add_function(wrap_pyfunction!(session::stream_transition, m)?)?;
    m.add_function(wrap_pyfunction!(session::host_path, m)?)?;
    Ok(())
}
