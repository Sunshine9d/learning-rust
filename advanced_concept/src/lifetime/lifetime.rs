fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
    if s1.len() > s2.len() {
        s1
    } else {
        s2
    }
}

// fn create_reference<'a>() -> &'a str {
//     let s = String::from("Hello");
//     &s
// }
fn create_reference() -> String {
    let s = String::from("Hello");
    s
}
//Lifetime elision
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

pub fn run() {
    let str1 = String::from("Hello");
    let str2 = "Rust";
    let result = longest(str1.as_str(), str2);
    println!("The longest   is: {}", result);
    println!("Reference: {}", create_reference());
    let str3 = String::from("Hello");
    let cloned_str = &str3;
    println!("Cloned string: {}, {}", cloned_str, str3);
    let sentence = String::from("Example of lifetimes");
    let word = first_word(&sentence);
    println!("First word in {} is {}",sentence, word);
    let greeting: &'static str = "Hello, world!";
    println!("{}", greeting);
    let mut s1 = "hello";
    s1 = "world";
} 