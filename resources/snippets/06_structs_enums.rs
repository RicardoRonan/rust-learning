#[derive(Debug, Clone, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    fn x(&self) -> i32 {
        self.x
    }

    fn shift(&mut self, dx: i32) {
        self.x += dx;
    }
}

enum Msg {
    Quit,
    Write(String),
    Move { x: i32, y: i32 },
}

fn label(msg: &Msg) -> &'static str {
    match msg {
        Msg::Quit => "quit",
        Msg::Write(s) if s.is_empty() => "empty",
        Msg::Write(_) => "write",
        Msg::Move { x, y: 0 } => {
            let _ = x;
            "horizontal"
        }
        Msg::Move { .. } => "move",
    }
}

fn bucket(n: i32) -> &'static str {
    match n {
        0 => "zero",
        n @ 1..=9 => {
            let _ = n;
            "digit"
        }
        _ => "big",
    }
}

fn main() {
    let mut p = Point::new(1, 2);
    assert_eq!(p.x(), 1);
    p.shift(3);
    assert_eq!(p, Point { x: 4, y: 2 });
    let q = Point { x: 0, ..p };
    assert_eq!(q.y, 2);

    assert_eq!(label(&Msg::Quit), "quit");
    assert_eq!(label(&Msg::Write(String::new())), "empty");
    assert_eq!(label(&Msg::Write(String::from("hi"))), "write");
    assert_eq!(label(&Msg::Move { x: 1, y: 0 }), "horizontal");
    assert_eq!(label(&Msg::Move { x: 1, y: 2 }), "move");
    assert_eq!(bucket(0), "zero");
    assert_eq!(bucket(4), "digit");
    assert_eq!(bucket(10), "big");
    assert!(matches!(Msg::Quit, Msg::Quit));
}
