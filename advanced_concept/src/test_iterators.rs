fn apply_to_each<F>(v: Vec<i32>, f: F)
where
    F: Fn(i32) -> i32,
{
    for x in v {
        println!("{}", f(x));
    }
}
pub fn run() {
    println!("Start simple");
    let numbers = vec![1, 2, 3, 4, 5, 6];
    let even_numbers: Vec<i32> = numbers.iter().filter(|&&x| x % 2 != 0 ).copied().collect();
    println!("Even numbers: {:?}", even_numbers);

    let mut count = 0;
    let mut increment = || -> i32 {
        count += 1;
        count
    };
    println!("First call: {:?}", increment());
    println!("Second call: {:?}", increment());
    // Using map to double elements in a vector
    let numbers1 = vec![1, 2, 3, 4];
    let doubled: Vec<i32> =  numbers1.iter().map(|x| x * 2).collect();
    println!("Doubled numbers: {:?}", doubled);

    // Combining iterators with filter and map
    let processed: Vec<i32> = numbers.iter().filter(|&x| x % 2 == 0).copied().map(|x| x * 2).collect();
    println!("Processed numbers: {:?}", processed);
    // Creating a complex iterator chain
    let numbers = vec![2, 5, 10, 12, 15];
    let result: i32 = numbers.iter()
        .filter(|&&x| x >= 10)
        .map(|&x| x * x)
        .sum();
    println!("Sum of squares of numbers >= 10: {}", result);
    // closure as function argument
    let numbers = vec![1, 2, 3, 4];
    apply_to_each(numbers, |x| x * 2);
}