use serde::{Deserialize, Serialize};
use std::path::Path;
use std::fs;
use crate::store::KeyValueStore;

#[derive(Serialize, Deserialize)]
struct PersistentData {
    data: Vec<(String, String)>,
}

impl KeyValueStore {
    pub async fn load(&self, path: &str) -> anyhow::Result<()> {
        if !Path::new(path).exists() {
            return Ok(());
        }
        let content = fs::read_to_string(path)?;
        let persistent_data: PersistentData = serde_json::from_str(&content)?;
        let mut map = self.map.lock().unwrap();
        map.extend(persistent_data.data);
        Ok(())
    }

    pub async fn save(&self, path: &str) -> anyhow::Result<()> {
        let map = self.map.lock().unwrap();
        let data: PersistentData = PersistentData {
            data: map.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        };
        let content = serde_json::to_string(&data)?;
        fs::write(path, content)?;
        Ok(())
    }
}