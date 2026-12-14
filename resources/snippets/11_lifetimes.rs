fn shortest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() <= b.len() { a } else { b }
}

fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}

fn pick<'a>(prefer_left: bool, left: &'a str, right: &'a str) -> &'a str {
    if prefer_left { left } else { right }
}

struct Line<'a> {
    text: &'a str,
}

impl Line<'_> {
    fn text(&self) -> &str {
        self.text
    }
}

fn label<'a>(line: &Line<'a>) -> &'a str {
    line.text
}

fn owned(s: &str) -> impl std::fmt::Display + use<> {
    s.len()
}

fn main() {
    assert_eq!(shortest("abcd", "xy"), "xy");
    assert_eq!(first_word("one two"), "one");
    assert_eq!(first_word(""), "");
    assert_eq!(pick(false, "left", "right"), "right");

    let line = Line { text: "hi" };
    assert_eq!(line.text(), "hi");
    assert_eq!(label(&line), "hi");

    let n = owned("hello");
    assert_eq!(n.to_string(), "5");
}
