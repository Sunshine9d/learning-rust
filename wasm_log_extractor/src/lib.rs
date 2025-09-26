use serde::ser::SerializeStruct;
use wasm_bindgen::prelude::*;
use serde::Serialize;

// Import the `console.log` function from the `console` Web API
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

// Define a macro for easier console logging
macro_rules! console_log {
    ($($t:tt)*) => (log(&format_args!($($t)*).to_string()))
}

// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global allocator
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;
// Export a `greet` function from Rust to JavaScript
#[wasm_bindgen]
pub fn greet(name: &str) {
    console_log!("Hello, {}!", name);
}


// Export a function that performs calculations
#[wasm_bindgen]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Export a function that works with strings
#[wasm_bindgen]
pub fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

// Export a struct
#[wasm_bindgen]
pub struct Calculator {
    value: f64,
}


#[wasm_bindgen]
impl Calculator {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Calculator {
        Calculator { value: 0.0 }
    }

    #[wasm_bindgen(getter)]
    pub fn value(&self) -> f64 {
        self.value
    }

    pub fn add(&mut self, x: f64) {
        self.value += x;
    }

    pub fn multiply(&mut self, x: f64) {
        self.value *= x;
    }

    pub fn reset(&mut self) {
        self.value = 0.0;
    }
}
pub enum LogLevel {
    Info,
    Warning,
    Error,
}

impl LogLevel {
    fn from_str(s: &str) -> Option<LogLevel> {
        match s.to_lowercase().as_str() {
            "info" => Some(LogLevel::Info),
            "warning" => Some(LogLevel::Warning),
            "error" => Some(LogLevel::Error),
            _ => None,
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Info => "INFO",
            LogLevel::Warning => "WARNING",
            LogLevel::Error => "ERROR",
        }
    }
}

pub struct LogEntry {
    pub message: String,
    pub level: String,
    pub timestamp: String,
}

impl Serialize for LogEntry {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("LogEntry", 3)?;
        state.serialize_field("message", &self.message)?;
        state.serialize_field("level", &self.level)?;
        state.serialize_field("timestamp", &self.timestamp)?;
        state.end()
    }
}


#[wasm_bindgen]
pub fn extra_log(log: &str) -> JsValue {
    let parts: Vec<&str> = log.splitn(3, ' ').collect();
    if parts.len() < 3 {
        return JsValue::from_str("Invalid log format");
    }
    let level = match LogLevel::from_str(parts[1]) {
        Some(lvl) => lvl,
        None => return JsValue::from_str("Unknown log level"),
    };
    let log_entry = LogEntry {
        message: parts[0].to_string(),
        level: level.as_str().to_string(),
        timestamp: parts[2].to_string(),
    };
    web_sys::console::log_1(&format!("[{}] {}", level.as_str(), log).into());
    JsValue::from_serde(&log_entry).unwrap_or(JsValue::from_str("Serialization error"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
