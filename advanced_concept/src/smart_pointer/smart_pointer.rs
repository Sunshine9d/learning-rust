use std::rc::Rc;
#[derive(Debug)]
struct Node {
    value: i32,
    left: Option<Rc<Node>>,
    right: Option<Rc<Node>>,
}
pub fn run() {
    // // Box
    // let box1 = Box::new(5);
    // let box2 = &box1;
    // println!("The box1 is {}, {}", box1, box2);

    let leaf = Rc::new(Node {
        value: 3,
        left: None,
        right: None,
    });
    let branch = Rc::new(Node {
        value: 5,
        left: Some(Rc::clone(&leaf)),
        right: None,
    });

    let root = Rc::new(Node {
        value: 10,
        left: Some(Rc::clone(&branch)),
        right: Some(Rc::clone(&leaf)),
    });
    print!("The root is {:?}", root);
    print!("The leaf is {:?}", Rc::strong_count(&leaf));
}