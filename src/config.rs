use std::collections::HashMap;
use std::fs;
use anyhow::{Result, anyhow};

pub fn load_config() -> Result<HashMap<String, HashMap<String, String>>> {
    let content = fs::read_to_string("config.toml").map_err(|_| anyhow!("config.toml not found"))?;
    let value: toml::Value = toml::from_str(&content)?;
    let mut config = HashMap::new();
    if let Some(table) = value.as_table() {
        for (key, val) in table {
            if let Some(table_val) = val.as_table() {
                let mut sub_config = HashMap::new();
                for (sub_key, sub_val) in table_val {
                    if let Some(str_val) = sub_val.as_str() {
                        sub_config.insert(sub_key.clone(), str_val.to_string());
                    } else if let Some(int_val) = sub_val.as_integer() {
                        sub_config.insert(sub_key.clone(), int_val.to_string());
                    } else if let Some(bool_val) = sub_val.as_bool() {
                        sub_config.insert(sub_key.clone(), bool_val.to_string());
                    }
                }
                config.insert(key.clone(), sub_config);
            }
        }
    }
    Ok(config)
}