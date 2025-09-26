use std::rc::Rc;
use std::cell::RefCell;
#[derive(Debug)]
struct Config {
    setting: RefCell<String>,
}

pub fn run() {
    let config = Rc::new(Config {
        setting: RefCell::new("Initial Setting".to_string()),
    });
    
    let module_a = Rc::clone(&config);
    let module_b = Rc::clone(&config);
    {
        let mut setting = module_a.setting.borrow_mut();
        *setting = "Updated Setting from Module A".to_string();
    }
    
    {
        let setting = module_b.setting.borrow();
        println!("Module B sees: {}", setting);
    }
    
    {
        let setting = config.setting.borrow();
        println!("Main module sees: {}", setting);
    }
}