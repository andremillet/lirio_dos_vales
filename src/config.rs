use std::collections::HashMap;
use std::fs;
use anyhow::{Result, anyhow};

pub fn load_config() -> Result<HashMap<String, String>> {
    let content = fs::read_to_string("config.toml").map_err(|_| anyhow!("config.toml not found"))?;
    let value: toml::Value = toml::from_str(&content)?;
    let mut config = HashMap::new();
    if let Some(table) = value.as_table() {
        for (key, val) in table {
            if let Some(action) = val.get("action").and_then(|v| v.as_str()) {
                config.insert(key.clone(), action.to_string());
            }
        }
    }
    Ok(config)
}