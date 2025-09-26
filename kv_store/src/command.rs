#[derive(Debug)]
pub enum Command {
    Get(String),
    Set(String, String),
    Delete(String),
    List,
    Exit,
    Unknown,
}

impl Command {
    pub fn parse(line: &str) -> Command {
        let parts: Vec<&str> = line.trim().splitn(3, ' ').collect();
        match parts.as_slice() {
            ["GET", key] => Command::Get(key.to_string()),
            ["SET", key, value] => Command::Set(key.to_string(), value.to_string()),
            ["DELETE", key] => Command::Delete(key.to_string()),
            ["LIST"] => Command::List,
            ["EXIT"] => Command::Exit,
            _ => Command::Unknown,
        }
    }
}

