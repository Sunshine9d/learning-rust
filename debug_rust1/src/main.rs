fn factorial(n: u32) -> u32 {
    if n == 0 {
        1
    } else {
        n * factorial(n - 1)
    }
}

fn main() {
    println!("Hello, world!");
    let result = factorial(5);
    println!("The factorial of 5 is: {}", result);
}
