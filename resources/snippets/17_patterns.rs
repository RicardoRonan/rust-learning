use std::fmt::{self, Display};

struct Port(u16);

impl Port {
    fn new(n: u16) -> Option<Self> {
        if n == 0 { None } else { Some(Self(n)) }
    }
}

impl Display for Port {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

fn needs_port(port: &Port) -> u16 {
    port.0
}

fn classify(ns: &[i32]) -> &'static str {
    match ns {
        [] => "empty",
        [_] => "one",
        [first, rest @ ..] => {
            let _ = (first, rest);
            "more"
        }
    }
}

fn die() -> ! {
    panic!("bug");
}

fn main() {
    let port = Port::new(80).expect("non-zero port");
    assert_eq!(needs_port(&port), 80);
    assert_eq!(port.to_string(), "80");
    assert!(Port::new(0).is_none());
    assert_eq!(classify(&[]), "empty");
    assert_eq!(classify(&[1]), "one");
    assert_eq!(classify(&[1, 2, 3]), "more");
    let _keep: fn() -> ! = die;
}
