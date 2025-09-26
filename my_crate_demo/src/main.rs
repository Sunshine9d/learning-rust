use regex::Regex;
fn main() {
    println!("Hello, world!");
    let email: &str = "example@example.com";
    let email_pattern: &str = r"^[\w._%+-]+@[\w.-]+\.[a-zA-Z]{2,}$";
    let re = Regex::new(email_pattern).unwrap();
    if re.is_match(email) {
        println!("{}, is a valid email address.", email);
    } else {
        println!("{}, is not a valid email address.", email);
    }
    let reverted = text_magic::reverse("Hello");
    println!("{}", reverted);
    let palindrome = text_magic::is_palindrome("Hello oll, eH");
    println!("{}", palindrome);
}