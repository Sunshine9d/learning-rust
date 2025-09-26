pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn reverse(input: &str) -> String {
    input.chars().rev().collect()
}

pub fn is_palindrome(input: &str) -> bool {
    let cleaned_input: String = input
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    println!("{}", cleaned_input);
    cleaned_input == reverse(&cleaned_input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn test_reverse() {
        let result = reverse("wizard");
        assert_eq!(result, "draziw");
    }

    #[test]
    fn test_is_palindrome() {
        let result = is_palindrome("A man, a plan, a canal, Panama");
        assert!(result);
        let result1 = is_palindrome("Rustacean");
        assert!(!result1);
    }
}
