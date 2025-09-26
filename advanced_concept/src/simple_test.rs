

macro_rules!  greet {
    ($name:expr) => {
        let mut name = $name;
        println!("Hello, {}!", $name);
        name = "NEW_NAME";
    };
}

use std::cell::RefCell;
use std::rc::{Rc, Weak};
#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

struct MyStruct {
    value: RefCell<i32>,
}

struct MyBox<T>(T);
impl<T> MyBox<T> {
    fn new(x: T) -> Self {
        MyBox(x)
    }
}

impl<T> std::ops::Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

struct Resource {
    name: String,
}

impl Drop for Resource {
    fn drop(&mut self) {
        println!("Releasing resource: {}", self.name);
    }
}

struct CustomSmartPointer {
    data: String,
}

impl  Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("Dropping CustomSmartPointer with data: {}", self.data);
    }
}

pub fn run() {
    let x = 5;
    let y = MyBox::new(x);
    println!("x = {}, y = {}", x, *y);
    let my_struct = MyStruct {
        value: RefCell::new(10),
    };
    {
        let mut value = my_struct.value.borrow_mut();
        *value += 10;
    }
    println!("Update value: {}", my_struct.value.borrow());
    let name = "Alice";
    greet!(name);
    println!("After macro: {}", name);
    
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
    println!("Leaf parent = {:?}", leaf.parent.borrow().upgrade());
}
