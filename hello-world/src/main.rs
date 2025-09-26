use std::time::Instant;
fn add(x: i32, y: i32) -> i32 {
    x + y
}

fn fib(n: i64) -> i64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib(n-1) + fib(n-2)
    }
}

fn simple() {
    let numb = 10;
    let numb_clone = numb;
    println!("{}, {}", numb, numb_clone);
    let s1 = String::from("Hello");
    let s3 = String::from("Hello");
    let s2 = s1;
    //println!("{}", s1);
    println!("{}", s2);
    let ss1 = "Hello";
    let ss2 = ss1;
    println!("{}", ss1);
    println!("{}", ss2);
    let x:i32 = 10;
    let y:i32 = 20;
    let r = add(x, y);
    println!("{}", r);
    let now = Instant::now();
    let result = fib(40);
    let elapsed = now.elapsed();
    println!("Result: {}, Time: {:.2?}", result, elapsed);
}

fn re_and_mutable() {

    let r;
    {

        let x = 5;
        // r = &x;
        r = x;
    }
    println!("{}", r);

}
fn ref_only_one(){

    let mut s = String::from("Hello");
    let r = &mut s;
    //let r1 = &mut s;
    r.push_str(", World");
    //r1.push_str(", Newer");
    println!("{}", s);
}
fn multi_ref() {

    let mut s = String::from("Hello");
    {

        let r1 = &s;
        let r2 = &s;
        println!("{}, {}", r1, r2);
    }
    let r3 = &mut s;
    r3.push_str("World");
    println!("{}", r3);

}
fn multi_only_one() {
    let mut s = String::from("Hello");
    let r1 = &s;
    let r3 = &s;
    println!("{}, {}", r1, r3);
    let r2 = &mut s;
    r2.push_str("World");
    println!("{}", r2);
    //println!("{}", r1);

}

struct Rectangle {

    width: u32,
    height: u32,
}

struct Owner {

    name: String,
}

struct House {

    owner: Owner,
    rooms: u32,
}

fn modify_dimensions(rect: &mut Rectangle) {

    rect.width = 40;
    rect.height = 60;
}

fn simple_struct() {
    let rect1 = Rectangle {

        width: 30,
        height: 50,
    };
    let mut rect2 = rect1;
    //println!("rect1 Width: {}", rect1.width);
    modify_dimensions(&mut rect2);
    println!("rect2 Width: {}",rect2.width);
    println!("rect2 Height: {}",rect2.height);
    let owner1 = Owner {

        name: String::from("Alice"),
    };
    // it work because not move to new ownership
    //println!("{}", owner1.name);
    let house1 = House {

        owner: owner1,
        rooms: 3,
    };
    //println!("{}", owner1.name);
    println!("House: -name {}, -room {}", house1.owner.name, house1.rooms);
}

// Enum
enum TrafficLight {

    Red,
    Yellow,
    Green,
}

impl TrafficLight {

    fn duration(&self) -> u8 {
        match self {
            TrafficLight::Red => 60,
            TrafficLight::Yellow => 5,
            TrafficLight::Green => 30,
        }
    }
}

enum JobStatus {
    Applied,
    Interviewing,
    Offered,
    Rejected,
}
struct Candidate {
    name: String,
    status: JobStatus,
}
impl Candidate {
    fn new(name: String, status: JobStatus) -> Candidate {
        Candidate{name, status}
    }
    fn get_status(&self) -> &str {
        match self.status {
            JobStatus::Applied => "Applied",
            JobStatus::Interviewing => "Interviewing",
            JobStatus::Offered => "Offered",
            JobStatus::Rejected => "Rejected",
        }
    }
    fn update_status(&mut self, new_status: JobStatus) {
        self.status = new_status;
    }
}
fn devide1(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Devision by zero is not allowed");
    }
    a / b
}
fn devide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err(String::from("Devision by zero error!"));
    }
    Ok(a / b)
}
// Using the ? operator for propagating errors
fn calculate() -> Result<(), String> {
    let result = devide(10.0, 0.0)?;
    println!("Result: {}", result);
    Ok(())
}
fn main() {
    //simple();
    //re_and_mutable();
    //ref_only_one();
    //multi_ref();
    //multi_only_one();
    simple_struct();
    let red_light = TrafficLight::Red;
    // let yellow_light = TrafficLight::Yellow;
    // let green_light = TrafficLight::Green;
    println!("Red light duration: {} seconds", red_light.duration());
    println!("Yellow light duration: {} seconds", red_light.duration());
    println!("Green light duration: {} seconds", red_light.duration());
    let candidate = Candidate::new(String::from("Alice"), JobStatus::Applied);
    //let devided = devide1(10, 0);
    //println!("{}", devided);
    if let Err(e) = calculate() {
        println!("Failed to calculate: {}", e);
    }
    println!("{} is currently {}", candidate.name, candidate.get_status());
    println!("----End");
}
