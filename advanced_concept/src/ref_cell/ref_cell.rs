use std::cell::RefCell;

struct ConfigManager {
    database_url: RefCell<String>,
    max_connections: RefCell<u32>,
}

impl ConfigManager {
    fn new(database_url: &str, max_connection: u32) -> Self {
        ConfigManager {
            database_url: RefCell::new(database_url.to_string()),
            max_connections: RefCell::new(max_connection),
        }
    }

    fn update_database_url(&self, new_url: &str) {
        let mut url = self.database_url.borrow_mut();
        *url = new_url.to_string();
    }
    fn update_max_connections(&self, new_max: u32) {
        let mut max = self.max_connections.borrow_mut();
        *max = new_max;
    }

    fn print_config(&self) {
        println!("Database URL: {}", self.database_url.borrow());
        println!("Max Connections: {}", self.max_connections.borrow());
    }
}  
pub fn run() {
    let config = ConfigManager::new("localhost:5432", 10);
    config.print_config();

    config.update_database_url("localhost:3306");
    config.update_max_connections(20);

    config.print_config();

}