// Lesson 1: Ownership & borrowing
// Goal: make this compile and print "5" then "hello world".
// Only change the function signatures and their call sites.
// Run: cargo run --bin 01_ownership

fn main() {
    let mut s = String::from("hello");
    print_len(s);
    add_world(s);
    println!("{s}"); // should print "hello world"
}

fn print_len(s: String) { println!("{}", s.len()); }
fn add_world(s: String) { s.push_str(" world"); }
