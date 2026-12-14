fn cleaned(words: &[&str]) -> Vec<String> {
    words
        .iter()
        .map(|word| word.trim())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

fn main() {
    let sum: i32 = [1, 2, 3, 4]
        .into_iter()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .sum();
    assert_eq!(sum, 20);

    let even_squares: i32 = (0..20).filter(|n| n % 2 == 0).map(|n| n * n).sum();
    assert_eq!(even_squares, 1140);

    assert_eq!(
        cleaned(&[" a ", "", "b"]),
        vec![String::from("a"), String::from("b")]
    );

    let parsed: Result<Vec<u32>, _> = ["1", "2", "3"].into_iter().map(str::parse).collect();
    assert_eq!(parsed, Ok(vec![1, 2, 3]));

    let bad: Result<Vec<u32>, _> = ["1", "x"].into_iter().map(str::parse).collect();
    assert!(bad.is_err());

    let owned = String::from("move");
    let len_of = move || owned.len();
    assert_eq!(len_of(), 4);
    assert_eq!(len_of(), 4);

    let shared = String::from("borrow");
    let len_of_shared = || shared.len();
    assert_eq!(len_of_shared(), 6);
    assert_eq!(shared, "borrow");
}
