fn print_owned(s: String) -> usize {
    s.len()
}

fn main() {
    let s = String::from("hello");
    let t = s;
    assert_eq!(t, "hello");

    let n = 5;
    let m = n;
    assert_eq!(n + m, 10);

    let owned = String::from("move");
    assert_eq!(print_owned(owned), 4);

    let pair = (String::from("a"), String::from("b"));
    let left = pair.0;
    assert_eq!(left, "a");
    assert_eq!(pair.1, "b");

    let copy = 7;
    let cloned = copy.clone();
    assert_eq!(copy, cloned);
}
