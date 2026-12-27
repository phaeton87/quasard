use crate::frame::{Session, md5, md5hex, now, random};
use crate::{MODEL, Rpc};
use anyhow::{Context, Result, ensure};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use openssl::{hash::MessageDigest, pkey::PKey, rand::rand_bytes, sign::Signer};
use reqwest::Url;
use rumqttc::{AsyncClient, Event, EventLoop, Incoming, MqttOptions, QoS, Transport};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashMap, net::Ipv4Addr, path::Path, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::timeout,
};

#[derive(Deserialize)]
struct Account {
    base_url: String,
    username: String,
    user_data: User,
    duid: Option<String>,
}
#[derive(Deserialize)]
struct User {
    token: String,
    rriot: Rriot,
}
#[derive(Deserialize)]
struct Rriot {
    u: String,
    k: String,
    h: String,
    s: String,
    r: Routes,
}
#[derive(Deserialize)]
struct Routes {
    a: String,
    m: String,
}
fn nonce(len: usize) -> Result<String> {
    let mut buf = vec![0; len];
    rand_bytes(&mut buf)?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}
impl Rriot {
    fn hawk(&self, path: &str) -> Result<String> {
        let ts = now()?;
        let n = nonce(6)?;
        let message = format!("{}:{}:{n}:{ts}:{}::", self.u, self.s, md5hex(path)?);
        let key = PKey::hmac(self.h.as_bytes())?;
        let mut signer = Signer::new(MessageDigest::sha256(), &key)?;
        signer.update(message.as_bytes())?;
        let mac = STANDARD.encode(signer.sign_to_vec()?);
        Ok(format!(
            "Hawk id=\"{}\",s=\"{}\",ts=\"{ts}\",nonce=\"{n}\",mac=\"{mac}\"",
            self.u, self.s
        ))
    }
}

fn id(v: &Value) -> Result<String> {
    if v.is_number() {
        return Ok(v.to_string());
    }
    Ok(v.as_str()
        .filter(|s| !s.is_empty())
        .context("missing identifier")?
        .into())
}

pub struct Device {
    topic: String,
    options: MqttOptions,
    endpoint: String,
    key: String,
    pub name: String,
    pub rooms: HashMap<String, String>,
    address: Option<Ipv4Addr>,
    lan: Option<Lan>,
    cloud: Option<Cloud>,
}
struct Lan {
    stream: TcpStream,
    session: Session,
}
struct Cloud {
    client: AsyncClient,
    events: EventLoop,
}

impl Lan {
    async fn send(&mut self, data: &[u8]) -> Result<()> {
        self.stream.write_u32(data.len().try_into()?).await?;
        self.stream.write_all(data).await?;
        Ok(())
    }
    async fn read(&mut self) -> Result<Vec<u8>> {
        let size = self.stream.read_u32().await?;
        ensure!((17..=65558).contains(&size), "invalid LAN packet length");
        let mut data = vec![0; size as usize];
        self.stream.read_exact(&mut data).await?;
        Ok(data)
    }
    async fn open(ip: Ipv4Addr, mode: Session) -> Result<Self> {
        ensure!(ip.is_private(), "not a private LAN address");
        let mut lan = Self {
            stream: TcpStream::connect((ip, 58867)).await?,
            session: mode,
        };
        let nonce = random()?;
        lan.send(&mode.hello(nonce)?).await?;
        let ack = lan.read().await?;
        ensure!(
            // The vendor reserves the final four bytes on an empty HELLO response.
            ack.len() == 21
                && (ack[17..] == [0; 4] || crc32fast::hash(&ack[..17]).to_be_bytes() == ack[17..])
                && ack[..3] == mode.hello(nonce)?[..3]
                && ack[15..17] == [0, 1]
                && ack[3..7] == 1u32.to_be_bytes(),
            "invalid hello"
        );
        if matches!(mode, Session::L01(..)) {
            lan.session = Session::L01(nonce, u32::from_be_bytes(ack[7..11].try_into()?));
        }
        Ok(lan)
    }
    async fn call(&mut self, method: &str, params: Value, key: &str) -> Result<Value> {
        let (id, msg) = self.session.request(method, params, key, None)?;
        self.send(&msg).await?;
        loop {
            let packet = self.read().await?;
            // L01 can acknowledge a request with an empty frame before sending the result.
            if packet.len() == 17 && packet[15..17] == [0, 5] {
                continue;
            }
            if let Some(value) = self.session.response(&packet, key, id)? {
                return Ok(value);
            }
        }
    }
}

impl Device {
    pub async fn discover(path: &Path) -> Result<Self> {
        let account: Account = serde_json::from_slice(&std::fs::read(path)?)?;
        let api = reqwest::Client::builder()
            .https_only(true)
            .no_proxy()
            .timeout(Duration::from_secs(8))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        let client = STANDARD.encode(md5(
            format!("{}{}", account.username, nonce(16)?).as_bytes()
        )?);
        let detail: Value = api
            .get(Url::parse(&account.base_url)?.join("/api/v1/getHomeDetail")?)
            .header("header_clientid", client)
            .header("authorization", account.user_data.token)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        ensure!(detail["code"] == 200, "account unavailable");
        let home = id(&detail["data"]["rrHomeId"])?;
        ensure!(home.chars().all(|c| c.is_ascii_digit()), "invalid home id");
        let path = format!("/v3/user/homes/{home}");
        let r = account.user_data.rriot;
        let response: Value = api
            .get(Url::parse(&r.r.a)?.join(&path)?)
            .header("authorization", r.hawk(&path)?)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        ensure!(response["success"] == true, "home unavailable");
        let data = &response["result"];
        let products = data["products"]
            .as_array()
            .context("no products")?
            .iter()
            .filter(|v| v["model"] == MODEL)
            .map(|v| id(&v["id"]))
            .collect::<Result<Vec<_>>>()?;
        let matches = ["devices", "receivedDevices"]
            .iter()
            .flat_map(|&key| data[key].as_array().into_iter().flatten())
            .filter(|v| id(&v["productId"]).is_ok_and(|p| products.contains(&p)))
            .filter(|v| account.duid.as_ref().is_none_or(|d| v["duid"] == *d))
            .collect::<Vec<_>>();
        ensure!(matches.len() == 1, "select exactly one Saros 10R");
        let robot = matches[0];
        let duid = id(&robot["duid"])?;
        ensure!(!duid.contains(['+', '#', '/']), "invalid device id");
        let key = id(&robot["localKey"])?;
        let name = id(&robot["name"])?;
        let mut rooms = HashMap::new();
        for room in data["rooms"].as_array().into_iter().flatten() {
            rooms.insert(id(&room["id"])?, id(&room["name"])?);
        }
        let broker = Url::parse(&r.r.m)?;
        ensure!(broker.scheme() == "ssl", "TLS broker required");
        let username = &md5hex(&format!("{}:{}", r.u, r.k))?[2..10];
        let password = &md5hex(&format!("{}:{}", r.s, r.k))?[16..];
        let mut options = MqttOptions::new(
            nonce(12)?,
            broker.host_str().context("broker host")?,
            broker.port().context("broker port")?,
        );
        options.set_credentials(username, password);
        options.set_keep_alive(Duration::from_secs(30));
        options.set_transport(Transport::tls_with_default_config());
        let topic = format!("{}/{username}/{duid}", r.u);
        let endpoint = STANDARD.encode(&md5(r.k.as_bytes())?[8..14]);
        Ok(Self {
            topic,
            options,
            endpoint,
            key,
            name,
            rooms,
            lan: None,
            address: None,
            cloud: None,
        })
    }

    async fn mqtt(&mut self, method: &str, params: Value) -> Result<Value> {
        let reply = format!("rr/m/o/{}", self.topic);
        if self.cloud.is_none() {
            let (client, mut events) = AsyncClient::new(self.options.clone(), 8);
            client.subscribe(&reply, QoS::AtLeastOnce).await?;
            loop {
                if let Event::Incoming(Incoming::SubAck(ack)) = events.poll().await? {
                    ensure!(
                        ack.return_codes
                            .iter()
                            .all(|code| matches!(code, rumqttc::SubscribeReasonCode::Success(_))),
                        "subscription refused"
                    );
                    break;
                }
            }
            self.cloud = Some(Cloud { client, events });
        }
        let cloud = self.cloud.as_mut().unwrap();
        let mut nonce = [0; 16];
        rand_bytes(&mut nonce)?;
        let security =
            json!({"endpoint":self.endpoint,"nonce":format!("{:032x}",u128::from_be_bytes(nonce))});
        let (id, frame) = Session::V1.request(method, params, &self.key, Some(security))?;
        cloud
            .client
            .publish(
                format!("rr/m/i/{}", self.topic),
                QoS::AtMostOnce,
                false,
                frame,
            )
            .await?;
        loop {
            if let Event::Incoming(Incoming::Publish(msg)) = cloud.events.poll().await?
                && msg.topic == reply
                && !msg.retain
                && let Some(v) = Session::V1.response(&msg.payload, &self.key, id)?
            {
                return Ok(v);
            }
        }
    }
    pub async fn begin(&mut self) {
        // A new session per operation avoids reusing a half-closed socket or
        // repeating a write whose acknowledgement may have been lost.
        self.lan = None;
        self.cloud = None;
        if self.address.is_none() {
            if let Ok(Ok(data)) = timeout(
                Duration::from_secs(5),
                self.mqtt("get_network_info", json!([])),
            )
            .await
            {
                let v = data.get(0).unwrap_or(&data);
                self.address = v["ip"]
                    .as_str()
                    .and_then(|ip| ip.parse::<Ipv4Addr>().ok())
                    .filter(Ipv4Addr::is_private);
            } else {
                self.cloud = None;
            }
        }
        if let Some(ip) = self.address {
            for mode in [Session::V1, Session::L01(0, 0)] {
                if let Ok(Ok(socket)) = timeout(Duration::from_secs(2), Lan::open(ip, mode)).await {
                    self.lan = Some(socket);
                    return;
                }
            }
            self.address = None;
        }
    }
    pub fn local(&self) -> bool {
        self.lan.is_some()
    }
    pub fn end(&mut self) {
        self.lan = None;
        self.cloud = None;
    }
}
impl Rpc for Device {
    async fn call(&mut self, method: &'static str, params: Value) -> Result<Value> {
        if let Some(lan) = &mut self.lan {
            let result = timeout(
                Duration::from_secs(4),
                lan.call(method, params.clone(), &self.key),
            )
            .await;
            if let Ok(Ok(value)) = result {
                return Ok(value);
            }
            self.lan = None;
            self.address = None;
            ensure!(
                matches!(method, "get_status" | "get_room_mapping"),
                "no confirmation for LAN command"
            );
        }
        timeout(Duration::from_secs(7), self.mqtt(method, params)).await?
    }
}
