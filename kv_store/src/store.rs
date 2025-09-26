use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug, Default)]
pub struct KeyValueStore {
    pub map: Mutex<HashMap<String, String>>,
}
impl KeyValueStore {
    pub fn new() -> Self {
        KeyValueStore {
            map: Mutex::new(HashMap::new()),
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let map = self.map.lock().unwrap();
        map.get(key).cloned()
    }

    pub fn set(&self, key: String, value: String) {
        let mut map = self.map.lock().unwrap();
        map.insert(key, value);
    }

    pub fn delete(&self, key: &str) -> Option<String> {
        let mut map = self.map.lock().unwrap();
        map.remove(key)
    }

    pub fn list(&self) -> Vec<String> {
        let map = self.map.lock().unwrap();
        map.keys().cloned().collect()
    }
}