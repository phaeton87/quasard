//! Framing used by the vendor V1 MQTT and V1/L01 LAN transports.
//! All cryptographic operations use the system OpenSSL implementation.
use anyhow::{Context, Result, ensure};
use openssl::{
    hash::{MessageDigest, hash},
    rand::rand_bytes,
    sha::sha256,
    symm::{self, Cipher},
};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> Result<u32> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs()
        .try_into()?)
}
pub fn random() -> Result<u32> {
    let mut b = [0; 4];
    rand_bytes(&mut b)?;
    Ok(u32::from_be_bytes(b))
}
pub fn md5(data: &[u8]) -> Result<Vec<u8>> {
    Ok(hash(MessageDigest::md5(), data)?.to_vec())
}
pub fn md5hex(data: &str) -> Result<String> {
    use std::fmt::Write;
    let mut hex = String::new();
    for b in md5(data.as_bytes())? {
        write!(&mut hex, "{b:02x}")?;
    }
    Ok(hex)
}

#[derive(Clone, Copy)]
pub enum Session {
    V1,
    L01(u32, u32),
}
impl Session {
    fn version(self) -> &'static [u8; 3] {
        match self {
            Self::V1 => b"1.0",
            Self::L01(..) => b"L01",
        }
    }
    fn payload(self, header: &[u8], secret: &str, data: &[u8], send: bool) -> Result<Vec<u8>> {
        let ts = u32::from_be_bytes(header[11..15].try_into()?);
        let stamp = format!("{ts:08x}");
        let mut material = [5, 6, 3, 7, 1, 2, 0, 4]
            .map(|i| stamp.as_bytes()[i])
            .to_vec();
        material.extend_from_slice(secret.as_bytes());
        material.extend_from_slice(b"TXdfu$jyZ#TZHsg4");
        match self {
            Self::V1 => {
                let key = md5(&material)?;
                if send {
                    Ok(symm::encrypt(Cipher::aes_128_ecb(), &key, None, data)?)
                } else {
                    Ok(symm::decrypt(Cipher::aes_128_ecb(), &key, None, data)?)
                }
            }
            Self::L01(connect, ack) => {
                let key = sha256(&material);
                let iv = sha256(&header[3..15]);
                let aad = [
                    &header[3..7],
                    &connect.to_be_bytes(),
                    &ack.to_be_bytes(),
                    &header[7..15],
                ]
                .concat();
                let cipher = Cipher::aes_256_gcm();
                if send {
                    let mut tag = [0; 16];
                    let mut out =
                        symm::encrypt_aead(cipher, &key, Some(&iv[..12]), &aad, data, &mut tag)?;
                    out.extend(tag);
                    Ok(out)
                } else {
                    ensure!(data.len() >= 16, "truncated GCM tag");
                    let (body, tag) = data.split_at(data.len() - 16);
                    Ok(symm::decrypt_aead(
                        cipher,
                        &key,
                        Some(&iv[..12]),
                        &aad,
                        body,
                        tag,
                    )?)
                }
            }
        }
    }
    pub fn hello(self, nonce: u32) -> Result<Vec<u8>> {
        let mut packet = [
            self.version().as_slice(),
            &1u32.to_be_bytes(),
            &nonce.to_be_bytes(),
            &now()?.to_be_bytes(),
            &0u16.to_be_bytes(),
        ]
        .concat();
        packet.extend(crc32fast::hash(&packet).to_be_bytes());
        Ok(packet)
    }
    pub fn request(
        self,
        method: &str,
        params: Value,
        secret: &str,
        security: Option<Value>,
    ) -> Result<(u32, Vec<u8>)> {
        let id = 10000 + random()? % 22768;
        let ts = now()?;
        let mut inner = json!({"id":id,"method":method,"params":params});
        let protocol = if let Some(security) = security {
            inner["security"] = security;
            101u16
        } else {
            4u16
        };
        let body = json!({"dps":{"101":inner.to_string()},"t":ts});
        let seq = 100000 + random()? % 900000;
        let nonce = random()?;
        let mut frame = [
            self.version().as_slice(),
            &seq.to_be_bytes(),
            &nonce.to_be_bytes(),
            &ts.to_be_bytes(),
            &protocol.to_be_bytes(),
        ]
        .concat();
        let data = self.payload(&frame, secret, &serde_json::to_vec(&body)?, true)?;
        frame.extend(u16::try_from(data.len())?.to_be_bytes());
        frame.extend(data);
        frame.extend(crc32fast::hash(&frame).to_be_bytes());
        Ok((id, frame))
    }
    pub fn response(self, frame: &[u8], secret: &str, id: u32) -> Result<Option<Value>> {
        ensure!(
            frame.len() >= 17 && frame[..3] == *self.version(),
            "unexpected response"
        );
        let protocol = u16::from_be_bytes(frame[15..17].try_into()?);
        if !matches!(protocol, 4 | 5 | 102) {
            return Ok(None);
        }
        ensure!(frame.len() >= 23, "missing payload");
        let len = u16::from_be_bytes(frame[17..19].try_into()?) as usize;
        ensure!(len + 23 == frame.len(), "bad response length");
        ensure!(
            crc32fast::hash(&frame[..19 + len]).to_be_bytes() == frame[19 + len..],
            "bad response CRC"
        );
        let bytes = self.payload(frame, secret, &frame[19..19 + len], false)?;
        let envelope: Value = serde_json::from_slice(&bytes)?;
        let Some(data) = envelope["dps"]["102"].as_str() else {
            return Ok(None);
        };
        let mut response: Value = serde_json::from_str(data)?;
        if response["id"] != id {
            return Ok(None);
        }
        ensure!(response["error"].is_null(), "device refused command");
        let result = response.get_mut("result").context("missing result")?.take();
        ensure!(
            !result.is_null() && result != "unknown_method" && result != "error",
            "device error"
        );
        Ok(Some(result))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codec_round_trip() -> Result<()> {
        for mode in [Session::V1, Session::L01(4, 8)] {
            let key = "test fixture key";
            let (_, packet) = mode.request("get_status", json!([]), key, None)?;
            let plain = mode.payload(&packet, key, &packet[19..packet.len() - 4], false)?;
            let data: Value = serde_json::from_slice(&plain)?;
            assert!(data["dps"]["101"].as_str().unwrap().contains("get_status"));
            assert_eq!(mode.hello(123)?.len(), 21);
            for n in 0..17 {
                assert!(mode.response(&packet[..n], key, 42).is_err());
            }
        }
        Ok(())
    }
}
