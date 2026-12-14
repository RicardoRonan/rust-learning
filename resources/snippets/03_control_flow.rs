// requires-rust: 1.95
struct User {
    active: bool,
    score: i32,
    name: &'static str,
}

fn find(id: i32) -> Option<User> {
    if id == 7 {
        Some(User {
            active: true,
            score: 3,
            name: "ada",
        })
    } else {
        None
    }
}

fn meaning(code: i32) -> Option<&'static str> {
    match code {
        1 => Some("one"),
        _ => None,
    }
}

fn main() {
    let n = 4;
    let label = if n % 2 == 0 { "even" } else { "odd" };
    assert_eq!(label, "even");

    let mut i = 0;
    let sum = loop {
        i += 1;
        if i == 3 {
            break i;
        }
    };
    assert_eq!(sum, 3);

    let names = ["a", "b"];
    let mut count = 0;
    for name in &names {
        count += name.len();
    }
    assert_eq!(count, 2);

    let maybe = Some(9);
    let Some(value) = maybe else {
        return;
    };
    assert_eq!(value, 9);

    if let Some(user) = find(7) && user.active && user.score > 0 {
        assert_eq!(user.name, "ada");
    } else {
        panic!("expected the let chain to match");
    }

    let code = 1;
    let msg = match code {
        c if let Some(text) = meaning(c) => text,
        _ => "unknown",
    };
    assert_eq!(msg, "one");
    assert_eq!(meaning(2), None);
}
