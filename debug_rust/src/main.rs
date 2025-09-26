// use env_logger;
use chrono::Local;
use env_logger::Builder;
use log::{debug, error, info, warn};
use std::io::Write;
use std::fs::OpenOptions;
fn main() {
    let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(false)
            .open("output.log")
            .unwrap();
    // Set up a logger implementation (example with env_logger)
    Builder::new()
    .filter(None, log::LevelFilter::Debug)
    .format(|buf, record | {
        writeln!(
            buf, 
            "{} [{}] - {}",
            Local::now().format("%Y-%m-%d %H:%M:%S"),
            record.level(),
            record.args(),
        )
    })
    .target(env_logger::Target::Pipe(Box::new(file)))
    .init();
    info!("Application started");
    let config_loaded = false;
    if !config_loaded {
        warn!("Configuration not loaded; using defaults");
    }
    let result: Result<i32, String> = divide(5, 3);
    match result {
        Err(err) => {
            error!("Failed to divided: {}",err);
        },
        Ok(value) => {
            info!("Division successful: {}", value)
        }
    }
    debug!("Application finished");
}


fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("Divide by zero"));
    }
    Ok(a / b)
}