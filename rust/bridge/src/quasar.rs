//! Device registration, local configuration and Glagol endpoints.
use super::*;
use openssl::{
    asn1::{Asn1Integer, Asn1Time},
    bn::BigNum,
    hash::MessageDigest,
    pkey::PKey,
    rsa::Rsa,
    sign::Signer,
    x509::{X509, X509NameBuilder},
};
pub struct Devices {
    root: PathBuf,
    lock: Mutex<()>,
    key: Vec<u8>,
}

fn read(path: &Path) -> Result<Value> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Null),
        Err(e) => Err(e.into()),
    }
}
fn certificate() -> Result<Value> {
    let key = PKey::from_rsa(Rsa::generate(2048)?)?;
    let mut name = X509NameBuilder::new()?;
    for (k, v) in [("C", "RU"), ("CN", "localhost"), ("O", "Yandex")] {
        name.append_entry_by_text(k, v)?;
    }
    let name = name.build();
    let mut cert = X509::builder()?;
    cert.set_version(2)?;
    cert.set_subject_name(&name)?;
    cert.set_issuer_name(&name)?;
    cert.set_pubkey(&key)?;
    let n = BigNum::from_u32(1)?;
    let serial = Asn1Integer::from_bn(&n)?;
    cert.set_serial_number(&serial)?;
    let before = Asn1Time::from_unix(now() as i64 - 86400)?;
    let after = Asn1Time::days_from_now(3650)?;
    cert.set_not_before(&before)?;
    cert.set_not_after(&after)?;
    cert.sign(&key, MessageDigest::sha256())?;
    Ok(
        json!({"security":{"server_certificate":String::from_utf8(cert.build().to_pem()?)?,
        "server_private_key":String::from_utf8(key.rsa()?.private_key_to_pem()?)?}}),
    )
}
impl Devices {
    pub fn new(root: &Path) -> Result<Self> {
        fs::create_dir_all(root.join("devices"))?;
        let path = root.join("glagol_jwt.key");
        if !path.exists() {
            private_file(&path, &random(32)?, false)?;
        }
        let key = fs::read(path)?;
        ensure!(key.len() >= 32, "invalid signing key");
        Ok(Self {
            root: root.into(),
            lock: Mutex::new(()),
            key,
        })
    }
    fn path(&self, id: &str) -> PathBuf {
        let mut name: String = id
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
            .collect();
        if name.is_empty() {
            name = "unknown".into();
        }
        self.root.join("devices").join(format!("{name}.json"))
    }
    pub fn list(&self) -> Result<Vec<Value>> {
        let mut paths: Vec<_> = fs::read_dir(self.root.join("devices"))?
            .map(|e| e.map(|f| f.path()))
            .collect::<std::io::Result<_>>()?;
        paths.sort();
        paths
            .into_iter()
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .map(|p| read(&p))
            .collect()
    }
    pub fn update(&self, id: &str, fields: Value, glagol: bool) -> Result<Value> {
        let _lock = self
            .lock
            .lock()
            .map_err(|_| anyhow::anyhow!("device lock"))?;
        let path = self.path(id);
        let mut device = read(&path)?;
        if device.is_null() {
            device = json!({"id":id});
        }
        let obj = device.as_object_mut().context("invalid device")?;
        obj.entry("id").or_insert(json!(id));
        let mut changed = !fields.as_object().is_none_or(|m| m.is_empty());
        if let Value::Object(updates) = fields {
            obj.extend(updates);
        }
        if glagol && !obj.contains_key("glagol") {
            obj.insert("glagol".into(), certificate()?);
            changed = true;
        }
        if changed {
            fs::create_dir_all(path.parent().unwrap())?;
            private_file(&path, &serde_json::to_vec_pretty(&device)?, true)?;
        }
        Ok(device)
    }
    fn capture(&self, key: &str) -> Result<Value> {
        read(&self.root.join("captured").join(format!("{key}.json")))
    }
    fn mac(&self, text: &str) -> Result<String> {
        let key = PKey::hmac(&self.key)?;
        let mut signer = Signer::new(MessageDigest::sha256(), &key)?;
        signer.update(text.as_bytes())?;
        Ok(URL_SAFE_NO_PAD.encode(signer.sign_to_vec()?))
    }
    fn sign(&self, claims: Value) -> Result<String> {
        let content = format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(br#"{"alg":"HS256","typ":"JWT"}"#),
            URL_SAFE_NO_PAD.encode(claims.to_string())
        );
        Ok(format!("{content}.{}", self.mac(&content)?))
    }
    fn valid(&self, body: &[u8]) -> Result<bool> {
        let t = std::str::from_utf8(body).unwrap_or("").trim();
        let Some((message, sig)) = t.rsplit_once('.') else {
            return Ok(false);
        };
        if message.split('.').count() != 2 {
            return Ok(false);
        }
        let expected = self.mac(message)?;
        Ok(expected.len() == sig.len() && openssl::memcmp::eq(expected.as_bytes(), sig.as_bytes()))
    }
}
fn defaults(cfg: &Value, name: &str) -> Value {
    json!({"locale":"ru-RU","name":name,"location":{"latitude":cfg["latitude"],"longitude":cfg["longitude"]},
          "dndMode":{"enabled":false,"features":{"allowIncomingCalls":false}},"standby":{"deepStandbyEnabled":true,"deepStandbyTimeoutMinutes":240}})
}
fn sync(app: &Bridge, id: &str) -> Result<Value> {
    let device = app.devices.update(id, Value::Null, true)?;
    let mut info = app.devices.capture("get_sync_info")?;
    if info.is_null() {
        let d = &app.cfg["device"];
        let mut config = defaults(d, s(&d["name"]));
        config["beta"] = json!(false);
        config["tv_beta"] = json!(false);
        info = json!({"alice_pro_subscription":{"enabled":false},"subscription":{"mode":"transaction"},"tags":[],
            "config":{"account_config":{"spotter":"alisa","jingle":false,"smartActivation":true,"contentAccess":"without",
            "childContentAccess":"children","aliceProactivity":false,"saveHistoryUsage":false},
            "device_config":config,"system_config":{"uniProxyUrl":"wss://uniproxy.alice.yandex.net/uni.ws","onlineSpotterEnabled":false}}});
    }
    info["glagol"] = device["glagol"].clone();
    info["status"] = json!("ok");
    let cfg = &mut info["config"];
    if !s(&device["name"]).is_empty() {
        cfg["device_config"]["name"] = device["name"].clone();
    }
    let sys = &mut cfg["system_config"];
    let url = s(&app.cfg["server"]["public_uniproxy_url"]);
    if !url.is_empty() {
        sys["uniProxyUrl"] = json!(url);
    }
    sys["voiceDialogSettings"]["useProtoAliceApi"] = json!(false);
    sys["voiceDialogSettings"]
        .as_object_mut()
        .context("invalid settings")?
        .remove("protoAliceApi");
    for k in ["allowFirmwareUpdate", "allowFirmwareUpdateV2"] {
        if let Some(field) = sys["com.yandex.launcher.updaterapp"]["settings"].get_mut(k) {
            *field = json!({"ota":false});
        }
    }
    for k in ["sendVinsRequestProto", "useVinsRequestProto"] {
        cfg.as_object_mut().context("invalid config")?.remove(k);
    }
    Ok(info)
}
fn device_list(app: &Bridge, id: &str) -> Result<Value> {
    let store = &app.devices;
    let mut list = store.capture("device_list")?["devices"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let cfg = &app.cfg["device"];
    let mut known = store.list()?;
    if !id.is_empty() {
        known.push(store.update(id, Value::Null, false)?);
    }
    for dev in known {
        let key = s(&dev["id"]);
        if key.is_empty()
            || (key != id && s(&dev["platform"]).is_empty())
            || list.iter().any(|v| v["id"] == key)
        {
            continue;
        }
        let name = dev["name"].as_str().unwrap_or(s(&cfg["name"]));
        list.push(json!({"activation_code":0,"activation_region":"RU","config":defaults(cfg,name),"glagol":{},"id":key,"name":name,
            "networkInfo":dev.get("networkInfo").cloned().unwrap_or(json!({})),"platform":dev["platform"].as_str().unwrap_or("yandexstation_2"),"promocode_activated":false,"tags":[]}));
    }
    for dev in &mut list {
        if dev.get("glagol").is_some() && !s(&dev["id"]).is_empty() {
            dev["glagol"] = store.update(s(&dev["id"]), Value::Null, true)?["glagol"].clone();
        }
    }
    Ok(json!({"devices":list,"status":"ok"}))
}
pub fn handle(app: &Bridge, method: &str, path: &str, q: Params, raw: &[u8]) -> Reply {
    let store = &app.devices;
    let device = &app.cfg["device"];
    let get = |k: &str| q.get(k).map(String::as_str).unwrap_or("");
    let id = get("device_id");
    let ts = now() as i64;
    let ok = json!({"status":"ok"});
    let value = match (method, path) {
        ("GET" | "HEAD", "/generate_204") => return Ok(StatusCode::NO_CONTENT.into_response()),
        ("POST", "/token") => {
            let form: Params = url::form_urlencoded::parse(raw).into_owned().collect();
            let f = |k: &str| form.get(k).map(String::as_str).unwrap_or("");
            let id = f("device_id");
            if !f("device_name").is_empty() {
                store.update(id, json!({"name":f("device_name")}), false)?;
            }
            let digest = |x: &str| hex(&sha256(x.as_bytes()));
            if f("grant_type") == "authorization_code" {
                let seed = format!("{}{id}", f("code"));
                json!({"access_token":format!("y0_{}",digest(&format!("access{seed}"))),"refresh_token":format!("1:{}",digest(&format!("refresh{seed}"))),"expires_in":31536000,"token_type":"bearer"})
            } else {
                let token = if f("grant_type") == "refresh_token" {
                    format!("y0_{}", digest(&format!("access{}", f("refresh_token"))))
                } else if f("access_token").is_empty() {
                    format!("y0_{}", hex(&random(24)?))
                } else {
                    f("access_token").to_owned()
                };
                json!({"access_token":token,"uid":device["uid"],"expires_in":31536000,"token_type":"bearer"})
            }
        }
        ("GET", "/analytics/startup") => {
            let uid = hex(&openssl::hash::hash(
                MessageDigest::md5(),
                format!("{}{}", get("deviceid"), get("api_key_128")).as_bytes(),
            )?);
            let mut hosts = json!({});
            for (key, server) in [
                ("check_updates", "analytics.mobile.yandex.net"),
                ("location", "rosenberg.appmetrica.yandex.net"),
                ("startup", "startup.mobile.yandex.net"),
                ("report", "report.appmetrica.yandex.net"),
                ("diagnostic", "report.appmetrica.yandex.net"),
            ] {
                hosts[key] = json!({"urls":[format!("https://{server}")]});
            }
            json!({"device_id":{"hash":u64::from_str_radix(&uid[..15],16)?.to_string()},"query_hosts":{"list":hosts},"uuid":{"value":uid}})
        }
        ("POST", "/report") => json!({"status":"accepted"}),
        ("POST", "/quasar_metrics/write/json/batch" | "/quasar_metrics/write/batch") => {
            json!([{"ResponseStatus":"OK"}])
        }
        ("POST", "/register") => {
            store.update(id,json!({"platform":q.get("platform"),"firmware":q.get("firmware_version"),"activation_code":q.get("activation_code"),"last_register":ts}),false)?;
            json!({"hasCriticalUpdate":false,"status":"ok"})
        }
        ("GET", "/check_updates") => json!({"hasUpdate":false}),
        ("POST", "/push_subscribe") => {
            json!({"sign":hex(&random(16)?),"status":"ok","ts":(ts+28800).to_string()})
        }
        ("GET", "/glagol/device_list" | "/glagol/family_device_list") => device_list(app, id)?,
        ("POST", "/tv/api/v4/updates" | "/tv/api/v5/updates") => {
            json!({"apps":[],"rom_update":null,"ab_update":null,"sys_recovery_update":null,"on_boot_update":null,"batches":[]})
        }
        ("GET", "/allow_update") => json!({"status":"ok","is_allowed":false,"allowed":false}),
        ("GET", "/get_sync_info") => sync(app, id)?,
        ("GET", "/get_timezone") => {
            json!({"timezone":device["timezone"],"offset_sec":device["timezone_offset_sec"],"status":"ok"})
        }
        ("GET", "/get_user_details") => {
            let captured = store.capture("user_details")?;
            if captured.is_null() {
                json!({"status":"ok","user_details":{"display_name":{"avatar":{"default":"0/0-0","empty":true},"name":device["display_name"]}}})
            } else {
                captured
            }
        }
        ("POST", "/update_device_state") => {
            store.update(id,json!({"platform":q.get("platform"),"networkInfo":serde_json::from_slice::<Value>(raw).unwrap_or(json!({}))}),false)?;
            ok
        }
        ("GET", "/glagol/token") => {
            json!({"status":"ok","token":store.sign(json!({"plt":get("platform"),"sub":id,"iss":"quasar-backend","aud":"glagol","iat":ts,"exp":ts+86400}))?})
        }
        ("POST", "/glagol/check_token" | "/check_token") => {
            json!({"status":"ok","valid":store.valid(raw)?})
        }
        ("POST", "/glagol/v2.0/check_token") => {
            json!({"status":"ok","guest":false,"owner":store.valid(raw)?})
        }
        _ => ok,
    };
    Ok(response(value))
}
