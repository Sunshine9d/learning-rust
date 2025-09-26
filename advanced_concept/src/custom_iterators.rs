

#[derive(Debug)]
struct Fibonacci {
    curr: u32,
    next: u32,
}
impl Fibonacci {
    fn new() -> Self {
        Fibonacci { curr: 0, next: 1 }
    }
}
impl Iterator for Fibonacci {
    type Item = u32;
    fn next(&mut self) -> Option<Self::Item> {
        let new_next = self.curr + self.next;
        let curr = self.curr;
        self.curr = self.next;
        self.next = new_next;
        println!("curr: {}, next: {}", curr, self.next);
        Some(curr)
    }
}
pub fn run() {
    let mut fib = Fibonacci::new();
    println!("Fibonacci: {:?}", fib.curr);
    for i in fib.take(10) {

    }
}