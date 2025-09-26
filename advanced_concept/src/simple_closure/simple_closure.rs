static GLOBAL_VAR: i32 = 10;
 fn apply_once<F>(mut g:F)
 where
     F: FnMut(),
 {
     g();
 }
pub fn run() {
    // let add = |x: i32, y: i32| x + y;
    // let result = add(5, 10);
    // println!("The result is: {}", result);
    // let closure = |x: i32| x + GLOBAL_VAR;
    // let result = closure(5);
    // println!("The result is: {}", result);
    let mut num = 5;
    let mut increment = |x: i32| num += x;
    increment(10);
    println!("The result is: {}", num);
    let mut name = String::from("Rust");
    let consume_name = || {
        name = String::from("Rust2");
        println!("Goodbye: {}", name);
    };
    apply_once(consume_name);
    let name = String::from("Rust1");
    println!("Name: {}", name);

}