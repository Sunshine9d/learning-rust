use std::cell::RefCell;
use std::rc::{Rc, Weak};
#[derive(Debug)]
struct Node {
    value: i32,
    // parent: RefCell<Option<Rc<Node>>>,
    parent: RefCell<Option<Weak<Node>>>,
    children: RefCell<Vec<Rc<Node>>>,
}
pub fn run(){
    let chill = Rc::new(Node {
        value: 3,
        parent: RefCell::new(None),
        children: RefCell::new(vec![]),
    });
    let parent = Rc::new(Node {
        value: 5,
        parent: RefCell::new(None),
        children: RefCell::new(vec![Rc::clone(&chill)]),
    });
    // *chill.parent.borrow_mut() = Some(Rc::clone(&parent));
    *chill.parent.borrow_mut() = Some(Rc::downgrade(&parent));
    // println!("parent: {:?}", parent);
    // println!("child: {:?}", chill);
    println!("children: (upgraded): {:?}", chill.parent.borrow().as_ref().unwrap().upgrade());
} 