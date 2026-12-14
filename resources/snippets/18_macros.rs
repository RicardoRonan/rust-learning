macro_rules! list {
    ($($x:expr),* $(,)?) => {{
        let mut v = Vec::new();
        $(v.push($x);)*
        v
    }};
}

macro_rules! min_of {
    ($a:expr, $b:expr) => {{
        let a = $a;
        let b = $b;
        if a < b { a } else { b }
    }};
}

fn main() {
    let values = list![1, 2, 3,];
    assert_eq!(values, vec![1, 2, 3]);
    assert_eq!(min_of!(3, 1), 1);
    assert_eq!(min_of!(1 + 1, 1), 1);

    let calls = std::cell::Cell::new(0);
    let left = min_of!(
        {
            calls.set(calls.get() + 1);
            4
        },
        2
    );
    assert_eq!(left, 2);
    assert_eq!(calls.get(), 1);
}
