use super::*;
pub struct Config {
    pub root: PathBuf,
    pub dir: PathBuf,
    pub values: Value,
}
impl std::ops::Deref for Config {
    type Target = Value;
    fn deref(&self) -> &Self::Target {
        &self.values
    }
}
impl Config {
    pub fn load() -> Result<Self> {
        use std::env;
        let root = env::current_dir()?;
        let path = env::var_os("ALICE_CONFIG")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("config.toml"));
        let src = fs::read_to_string(&path).context("config.toml unavailable")?;
        let file = toml::from_str::<Value>(src.trim_start_matches('\u{feff}'))
            .map_err(|_| anyhow::anyhow!("invalid TOML"))?;
        let mut values: Value = serde_json::from_str(crate::defaults::DEFAULTS)?;
        for (group, fields) in values.as_object_mut().unwrap() {
            for (key, v) in fields.as_object_mut().unwrap() {
                let name = format!("ALICE_{group}_{key}").to_uppercase();
                if let Ok(raw) = env::var(&name) {
                    *v = match v {
                        Value::Bool(_) => json!(matches!(
                            raw.trim().to_lowercase().as_str(),
                            "1" | "yes" | "true" | "on"
                        )),
                        Value::String(_) => json!(raw),
                        _ => {
                            serde_json::from_str(&raw).with_context(|| format!("invalid {name}"))?
                        }
                    };
                } else if let Some(val) = file[group.as_str()].get(key.as_str()) {
                    ensure!(
                        std::mem::discriminant(v) == std::mem::discriminant(val),
                        "bad type for {name}"
                    );
                    *v = val.clone();
                }
            }
        }
        let dir = root.join(s(&values["server"]["data_dir"]));
        ensure!(
            !s(&values["server"]["data_dir"]).is_empty(),
            "missing data directory"
        );
        Ok(Self { root, dir, values })
    }
}
