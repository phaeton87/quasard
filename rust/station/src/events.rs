//! Conversion between station generations. Preserve 64-bit proto fields as JSON strings.
use base64::{Engine, engine::general_purpose::STANDARD};
use prost_reflect::{DynamicMessage, Kind};
use serde_json::{Value, json};

use crate::wire::{schema, to_json, to_wire};

const REASONS: [(i64, &str); 6] = [
    (0, "OK"),
    (2, "INTERNAL_ERROR"),
    (5, "STOP_RECORDING"),
    (6, "AUDIO_SOURCE_STOPPED"),
    (7, "CANCEL"),
    (8, "NO_SPEECH"),
];

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}
fn number(value: &Value) -> i64 {
    value
        .as_i64()
        .or_else(|| text(value).parse().ok())
        .unwrap_or_default()
}
fn object(value: &Value) -> Value {
    if value.is_null() {
        json!({})
    } else {
        value.clone()
    }
}
fn items(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn raw_state(kind: &str, data: &Value) -> Option<Value> {
    let bytes = STANDARD.decode(data.as_str()?).ok()?;
    let mut desc = schema(true).ok()?;
    for field in ["Event", kind, "Request", "DeviceState"] {
        let Kind::Message(inner) = desc.get_field_by_name(field)?.kind() else {
            return None;
        };
        desc = inner;
    }
    let msg = DynamicMessage::decode(desc, bytes.as_slice()).ok()?;
    to_json(&msg).ok()
}

pub fn client(m: &Value) -> Option<Value> {
    if let Some(sc) = m.get("StreamControl") {
        let (action, reason) = if sc.get("SpotterEnd").is_some() {
            (2, 0)
        } else {
            let close = sc.get("Close")?;
            (
                0,
                REASONS
                    .iter()
                    .find(|r| r.1 == text(&close["Reason"]))
                    .map_or(0, |r| r.0),
            )
        };
        return Some(json!({"streamcontrol": {"action":action,"reason":reason,
            "streamId":number(&sc["StreamId"]), "messageId":text(&sc["MessageId"])}}));
    }
    let event = m.get("Event")?.as_object().filter(|v| !v.is_empty())?;
    let h = &m["Event"]["Header"];
    let kind = event
        .keys()
        .find(|k| *k != "Header")
        .map_or("Unknown", String::as_str);
    let body = &m["Event"][kind];
    let (ns, name) = match kind {
        "SynchronizeStateRequest" => ("System", "SynchronizeState"),
        "VoiceInput" | "TextInput" | "CancelRequest" => ("Vins", kind),
        "Ack" | "Ping" => ("System", kind),
        "LogSpotter" => ("Log", "Spotter"),
        "RequestStat" => ("Log", kind),
        _ => ("Proto", kind),
    };
    let mut header = json!({"namespace":ns, "name":name, "messageId":text(&h["MessageId"]),
                             "refMessageId":text(&h["RefMessageId"])});
    if let Some(id) = h.get("StreamId") {
        header["streamId"] = json!(number(id));
    }
    let payload = match kind {
        "RequestStat" => {
            let id = text(&body["RequestMessageId"]);
            json!({"proto":object(body), "refMessageId":if id.is_empty() { text(&h["RefMessageId"]) } else { id },
                  "timestamps":{"onSoundPlayerBeginTime":body["Timestamps"].get("OnSoundPlayerBeginTime").cloned().unwrap_or(json!(""))}})
        }
        "VoiceInput" | "TextInput" => {
            let req = &body["Request"];
            let e = &req["Event"];
            let state = raw_state(kind, &req["DeviceStateRaw"]);
            let state = state.as_ref().unwrap_or(&req["DeviceState"]);
            let ty = if kind == "TextInput" && e["Type"].is_null() {
                json!("text_input")
            } else {
                e["Type"].clone()
            };
            json!({
                "header":{"request_id":body["Header"]["RequestId"],
                    "sequence_number":body["Header"].get("SequenceNumber").cloned().unwrap_or(json!(0))},
                "enable_spotter_validation":body["EnableSpotterValidation"].as_bool().unwrap_or(false),
                "request":{"event":{"type":ty,"text":e["Text"],"name":e["Name"],"payload":object(&e["Payload"])}},
                "audio_player_state":object(&state["AudioPlayer"]), "music_state":object(&state["Music"])
            })
        }
        _ => json!({"proto":object(body)}),
    };
    Some(json!({"event":{"header":header,"payload":payload}}))
}

fn directives(v: &Value) -> Vec<Value> {
    items(v).map(|d| {
        let name = text(&d["name"]);
        let mut result = json!({"Name":name,"Type":d["type"].as_str().unwrap_or("client_action"),
            "AnalyticsType":d["sub_name"].as_str().filter(|s| !s.is_empty()).unwrap_or(name),
            "Payload":object(&d["payload"])});
        if d["is_led_silent"] == true { result["IsLedSilent"] = json!(true); }
        result
    }).collect()
}

fn response(p: &Value) -> Value {
    let r = &p["response"];
    let v = &p["voice_response"];
    let h = &p["header"];
    let id = text(&h["request_id"]);
    let mut voice = json!({"HasVoiceResponse":v["has_voice_response"] == true, "ShouldListen":v["should_listen"] == true});
    if v["output_speech"]
        .as_object()
        .is_some_and(|s| !s.is_empty())
    {
        voice["OutputSpeech"] = json!({"Text":text(&v["output_speech"]["text"])});
    }
    let cards: Vec<_> = items(&r["cards"])
        .map(|c| {
            json!({"Type":c["type"].as_str().unwrap_or("simple_text"),
        "Text":text(&c["text"]), "CardId":text(&c["card_id"])})
        })
        .collect();
    json!({"Header":{"RequestId":id,"ResponseId":text(&h["response_id"]),
        "SequenceNumber":h.get("sequence_number").filter(|s| !s.is_null()).cloned().unwrap_or(json!(0)),"ParentRequestId":id},
        "Response":{"Cards":cards,"Directives":directives(&r["directives"])}, "VoiceResponse":voice})
}

pub fn server(m: &Value) -> Option<Value> {
    if let Some(sc) = m.get("streamcontrol") {
        let reason = REASONS
            .iter()
            .find(|r| r.0 == number(&sc["reason"]))
            .map_or("OK", |r| r.1);
        return Some(
            json!({"StreamControl":{"StreamId":sc["streamId"],"MessageId":text(&sc["messageId"]),"Close":{"Reason":reason}}}),
        );
    }
    let d = &m["directive"];
    let h = &d["header"];
    let p = &d["payload"];
    let mut header =
        json!({"MessageId":text(&h["messageId"]), "RefMessageId":text(&h["refMessageId"])});
    if let Some(id) = h.get("streamId") {
        header["StreamId"] = id.clone();
    }
    let (kind, body) = match (text(&h["namespace"]), text(&h["name"])) {
        ("System", "SynchronizeStateResponse") => (
            "SynchronizeStateResponse",
            json!({"SessionId":text(&p["SessionId"])}),
        ),
        ("System", "Push") => {
            header["Ack"] = h.get("ack").cloned().unwrap_or(json!(0));
            ("Push", json!({"Directives":directives(&p["directives"])}))
        }
        ("System", "InputStartAck") => (
            "InputStartAck",
            json!({"RequestStartTime":p["input_start_ack"]["request_start_time"]}),
        ),
        ("ASR", "Result") => {
            let rec: Vec<_> = items(&p["recognition"])
                .filter(|r| !text(&r["normalized"]).is_empty())
                .map(|r| {
                    let words: Vec<_> = items(&r["words"])
                        .map(|w| json!({"Value":w["value"],"Confidence":0.999}))
                        .collect();
                    json!({"Normalized":r["normalized"],"Confidence":0.999,"Words":words})
                })
                .collect();
            (
                "AsrResult",
                json!({"EndOfUtt":p["endOfUtt"],"MessagesCount":1,"Recognition":rec}),
            )
        }
        ("Spotter", "Validation") => (
            "SpotterValidation",
            json!({"Result":if p["valid"]==true || number(&p["valid"])!=0 {"Ok"} else {"SpottingRejected"}}),
        ),
        ("Log", "Ack") => ("LogAck", json!({})),
        ("Log", "RequestStatAck") => ("RequestStatAck", json!({})),
        ("TTS", "Speak") => (
            "TtsSpeak",
            json!({"Format":p["format"].as_str().unwrap_or("audio/opus"), "LazyTtsStreaming":false}),
        ),
        ("Vins", "VinsResponse") => ("AliceResponse", response(p)),
        _ => return None,
    };
    Some(json!({"Event":{"Header":header,(kind):body}}))
}

pub fn from_station(frame: &[u8]) -> Result<Option<Value>, String> {
    Ok(client(&crate::wire::read(frame, true)?))
}

pub fn to_station(data: &Value) -> Result<Option<Vec<u8>>, String> {
    server(data).map(|m| to_wire(m, false)).transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{read, to_wire};

    #[test]
    fn end_of_speech_and_close() {
        let event = json!({"StreamControl":{"StreamId":17,"MessageId":"abc","SpotterEnd":{}}});
        let bytes = to_wire(event, true).unwrap();
        assert!(bytes.starts_with(b"AAPI"));
        let decoded = from_station(&bytes).unwrap().unwrap();
        assert_eq!(decoded["streamcontrol"]["action"], 2);
        assert_eq!(decoded["streamcontrol"]["streamId"], 17);
        let close = json!({"streamcontrol":{"streamId":17,"messageId":"abc","reason":7}});
        let bytes = to_station(&close).unwrap().unwrap();
        let reply = read(&bytes, false).unwrap();
        assert_eq!(reply["StreamControl"]["Close"]["Reason"], "CANCEL");
    }

    #[test]
    fn malformed_or_unsupported() {
        assert!(read(b"", true).is_err());
        assert!(read(b"AAPI\xff", true).is_err());
        assert_eq!(
            to_station(&json!({"directive":{"header":{"name":"nope"}}})).unwrap(),
            None
        );
    }
}
