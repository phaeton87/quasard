use prost::Message;
use prost_reflect::{
    DescriptorPool, DeserializeOptions, DynamicMessage, MessageDescriptor, SerializeOptions,
};
use std::sync::OnceLock;

const MAGIC: &[u8] = b"AAPI";
const SCHEMA: &[u8] = include_bytes!("../../../alice_server/aliceapi.desc");

pub(crate) fn bad(err: impl std::fmt::Display) -> String {
    err.to_string()
}

pub(crate) fn schema(client: bool) -> Result<MessageDescriptor, String> {
    static POOL: OnceLock<Result<DescriptorPool, String>> = OnceLock::new();
    let pool = POOL
        .get_or_init(|| DescriptorPool::decode(SCHEMA).map_err(|e| e.to_string()))
        .as_ref()
        .map_err(bad)?;
    let name = if client {
        "NAlice.NAliceApi.TClientMessage"
    } else {
        "NAlice.NAliceApi.TServerMessage"
    };
    pool.get_message_by_name(name)
        .ok_or_else(|| bad("missing AAPI descriptor"))
}

use serde_json::Value;

pub(crate) fn to_json(message: &DynamicMessage) -> Result<Value, String> {
    // Use the JSON formatter so protobuf float32 values keep their shortest
    // roundtrip representation instead of exposing f64 conversion artifacts.
    let mut out = serde_json::Serializer::new(Vec::new());
    message
        .serialize_with_options(
            &mut out,
            &SerializeOptions::new().use_proto_field_name(true),
        )
        .map_err(bad)?;
    serde_json::from_slice(&out.into_inner()).map_err(bad)
}
pub fn read(frame: &[u8], client: bool) -> Result<Value, String> {
    let raw = frame
        .strip_prefix(MAGIC)
        .ok_or_else(|| bad("invalid AAPI prefix"))?;
    to_json(&DynamicMessage::decode(schema(client)?, raw).map_err(bad)?)
}
pub fn to_wire(data: Value, client: bool) -> Result<Vec<u8>, String> {
    let message = DynamicMessage::deserialize_with_options(
        schema(client)?,
        data,
        &DeserializeOptions::new().deny_unknown_fields(false),
    )
    .map_err(bad)?;
    let mut buf = Vec::with_capacity(MAGIC.len() + message.encoded_len());
    buf.extend_from_slice(MAGIC);
    message.encode(&mut buf).map_err(bad)?;
    Ok(buf)
}
