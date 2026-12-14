# 05. Borrows, slices, strings

Best long explanation: The Book, chapter 4, references and slices. Effective Rust item 8 and item 15.

Runnable notes: `resources/snippets/05_borrows.rs`.

## Shared and exclusive

`&T` is a shared borrow. You may have many. Through a shared borrow the value stays where it is, and this path does not mutate it.

`&mut T` is an exclusive borrow. You may have one. This is the path that mutates.

The owner stays the owner. A borrow does not free the value.

```rust
fn len_of(s: &String) -> usize {
    s.len()
}

fn push_bang(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hello");
    println!("{}", len_of(&s));
    push_bang(&mut s);
    println!("{s}");
}
```

The borrow checker ends a borrow at its last use (non-lexical lifetimes), so a shared borrow may be finished before a later exclusive borrow of the same value:

```rust
let mut s = String::from("a");
let r = &s;
println!("{r}"); // last use of r
s.push_str("b");
```

Using `r` after `push_str` is `E0502`. Two overlapping `&mut` borrows are `E0499`.

A reference is never dangling. The compiler rejects a function that returns a reference to its own local (`E0597` or a related lifetime error). Lesson 11 is the case where the reference is to an argument and you must say so.

## Deref coercion

`String` implements `Deref<Target = str>`. `Vec<T>` implements `Deref<Target = [T]>`. At a function argument, `&String` coerces to `&str`, and `&Vec<T>` coerces to `&[T]`. Method calls auto-deref, so `s.len()` on a `String` finds `str::len`.

```rust
fn len_of(s: &str) -> usize { s.len() }

fn main() {
    let s = String::from("hello");
    assert_eq!(len_of(&s), 5);
}
```

Prefer `&str` and `&[T]` on functions that only need to look. The caller can pass a `String`, a literal, or a slice. Ask for `&mut String` or `&mut Vec<T>` when you will grow the buffer. Ask for `String` or `Vec<T>` when you will store it.

## Slices

`&s[0..5]` is a `&str` borrowing those bytes. The range must land on a character boundary, and inside the length. A bad range panics. `s.get(0..5)` returns `Option<&str>`.

`&arr[1..3]` is `&[T]`.

## The string family

| Type | Owns? | Bytes |
| --- | --- | --- |
| `String` | yes, growable | UTF-8 |
| `&str` | borrow | UTF-8 |
| `char` | value | one Unicode scalar |
| `OsString`, `OsStr` | owned, borrowed | what the OS allows, which may be non-UTF-8 |
| `PathBuf`, `Path` | owned, borrowed | a path, built on `OsStr` |
| `CString`, `CStr` | owned, borrowed | bytes for C, no interior 0 |
| `Cow<'_, str>` | borrowed or owned | UTF-8, cloned when you need to mutate a borrow |

Build a `String` with `String::from`, `.to_owned()`, `.to_string()`, or `format!`. `format!` always allocates.

`"hello"` is `&'static str`. The bytes live in the binary.

`len` is the byte count. `"hello".len()` is 5. `"é".len()` is 2. `chars().count()` counts scalars. A user-visible character (a grapheme cluster) can be several scalars. Count those with the `unicode-segmentation` crate when you are slicing text for display.

There is no `s[0]` on a `str`. Use `chars`, `bytes`, or `get`.

## Write these down

- Many `&T`, or one `&mut T`. The owner remains.
- The borrow ends at the last use.
- Take `&str` and `&[T]` to read. Take `&mut String` and `&mut Vec<T>` to grow. Take ownership to store.
- `len` on a string is bytes.

## Trap

Holding a borrow across a mutation you need, or across a call that wants `&mut`. Shrink the borrow: do the read, drop the reference (end its last use), then mutate. Cloning the data is the other exit. Owning an index (`usize` into a `Vec`) is the third, and it is how you avoid a self-borrow when a struct method wants `&mut self` and a field reference at the same time.

## Drill

Finish `src/bin/01_ownership.rs` if it is still open.

Then in a scratch file, write `fn second_word(s: &str) -> &str` that returns the second whitespace-separated word, or `""` when there is no second word. Call it with a `String` and with a literal. The lifetime can stay implicit. Lesson 11 shows why that compiles.

## Sources

- https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html
- https://doc.rust-lang.org/book/ch04-03-slices.html
- https://doc.rust-lang.org/book/ch08-02-strings.html
- https://doc.rust-lang.org/std/string/struct.String.html
- https://effective-rust.com/
