pub fn run() {
    let numbers = vec![3, 15, 7, 12, 9, 18, 6, 21];
    for number in numbers.iter() {
        println!("{}", number);
    }
    let num = 1;
    let mut num2 = num;
    num2 += 1;
    println!("num: {}, num2: {}", num, num2);
    let mut iter = numbers.iter();
    println!("iter: {:?}", iter.next());
    while let Some(num) = iter.next() {
        println!("iter: {}", num);
    }

    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    println!("doubled: {:?}", doubled);
    println!("doubled: {:?}", numbers);

    let filtered: Vec<i32> = numbers.iter().filter(|&&x| x > 10).copied().collect();
    println!("filtered: {:?}", filtered);
    let more_numbers = vec![5, 6, 7];
    let all_numbers: Vec<i32> = numbers.iter().chain(more_numbers.iter()).copied().collect();
    println!("all_numbers: {:?}", all_numbers);

    // move
    let mut names = vec!["Alice", "Bob", "Charlie"];
    for name in names.iter_mut() {
        println!("name: {}", name);
        *name = "Dave";
    }
    println!("names: {:?}", names);
}
