fn len_of(s: &str) -> usize {
    s.len()
}

fn push_bang(s: &mut String) {
    s.push('!');
}

fn second_word(s: &str) -> &str {
    s.split_whitespace().nth(1).unwrap_or("")
}

fn main() {
    let mut s = String::from("hello");
    assert_eq!(len_of(&s), 5);
    push_bang(&mut s);
    assert_eq!(s, "hello!");

    let mut t = String::from("a");
    let view = &t;
    assert_eq!(view, "a");
    t.push_str("b");
    assert_eq!(t, "ab");

    let text = String::from("one two three");
    assert_eq!(second_word(&text), "two");
    assert_eq!(second_word("only"), "");
    assert_eq!(second_word(""), "");
    assert_eq!("é".len(), 2);
    assert_eq!("é".chars().count(), 1);
    assert_eq!(text.get(0..3), Some("one"));
    assert_eq!("hello".get(1..2), Some("e"));
}
