# 11. Lifetimes

Best long explanation: The Book, chapter 10, the lifetime section. Then the pretzelhammer notes, which fix the usual wrong pictures: https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md

Effective Rust item 14. The nomicon's subtyping chapter is the variance reference, later: https://doc.rust-lang.org/nomicon/subtyping.html

Runnable notes: `resources/snippets/11_lifetimes.rs`.

## What a lifetime is

A lifetime is the stretch of the program where a borrow is valid. The compiler tracks those stretches. You write `'a` when two borrows have to be connected and the compiler refuses to guess which input the output came from.

`'a` does not change how long a value lives. The owner does that. `'a` names the borrow.

```rust
fn shortest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() <= b.len() { a } else { b }
}
```

The result borrows from one of the arguments. The caller must keep both alive as long as they use the result, because the signature says the result may borrow either one. A tighter signature would need two lifetimes and a different return type, and you often cannot express "this one or that one" more tightly than a shared lifetime.

A struct that stores a reference names the lifetime:

```rust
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
```

The method `text` compiles with no lifetimes written, because the input is `&self` and elision assigns that lifetime to the output. The free function `label` does not. `&Line<'a>` carries two lifetimes: the borrow of the struct, and `'a` inside it. The compiler will not pick which one the returned `&str` uses (`E0106`). The text comes from `'a`, so the signature names `'a`.

Elision covers the method. It does not cover every free function that touches a struct full of references.

## Elision

The compiler inserts lifetimes using three rules:

1. Each lifetime you left out on an input becomes its own lifetime parameter.
2. If there is exactly one input lifetime, every output lifetime you left out uses that one.
3. If there are several input lifetimes and one of them is `&self` or `&mut self`, every output lifetime you left out uses `self`'s lifetime.

Anything else is an error (`E0106`) and you write the lifetimes. That error means "which input does this output borrow?"

`'_` is "there is a lifetime here, I am not naming it".

## `'static`

A reference `&'static T` borrows data that lasts for the rest of the program: string literals, and `static` items.

A bound `T: 'static` means you may keep a `T` until the process ends. A `String` meets it, because the `String` owns its buffer. A `&'a str` meets `T: 'static` when `'a` is `'static`. `thread::spawn` asks for `'static` because the new thread can outlive the function that spawned it. Lesson 15 shows `thread::scope`, which is how you borrow stack data across threads without that bound.

## When you change the design

Long lifetime errors are often a design that stored a borrow where an owned value, an index, or a callback would be simpler.

- Return `String` when the function creates the text.
- Store `String` in the struct when the struct should outlive the caller.
- Store `usize` into a `Vec` the owner also holds, when two fields would otherwise borrow each other.
- Take a closure and call it while the borrow is alive, when the caller wanted to "return a reference into my temporary".

Write an explicit lifetime when the function really returns a borrow of an input and you want that to be visible. `shortest` above is that case.

## Return-position `impl Trait` capture

Since Rust 1.85, edition 2024, returning `impl Trait` captures the lifetimes in scope. A function that takes `&u8` and returns an owned value behind `impl Display` still captures that borrow, so the caller treats the result as borrowing the input. On edition 2021 the same function does not capture that lifetime. The concept is which borrows the signature actually uses.

Opt out when the return value does not borrow the inputs:

```rust
fn owned(s: &str) -> impl std::fmt::Display + use<> {
    s.len()
}
```

`+ use<'a, T>` lists what you do capture. The edition guide has the migration page. Link from lesson 01.

## Variance, one paragraph

You can ignore variance until an error mentions subtyping. The fact that matters first: a shared reference `&'a T` may be shortened to a smaller lifetime (that is covariance in `'a`). `&mut T` is invariant in `T`, so you cannot treat `&mut &'long T` as `&mut &'short T`. The nomicon page above is the map. Rust for Rustaceans spends a chapter on it. Read that chapter when you are writing an unsafe abstraction or a tricky lifetime API, not on day one.

`for<'a> fn(&'a str) -> &'a str` is a higher-ranked bound: the function works for every lifetime, not one lifetime chosen by the caller. You meet it when a closure's error says the `Fn` impl is not general enough. The usual fix is to annotate the closure argument: `|s: &str|`.

`PhantomData<T>` on a struct tells the compiler the struct behaves as if it stored a `T`. You need it for an unused type parameter, and for some unsafe owners. The nomicon's phantom-data chapter is the reference.

## Write these down

- A lifetime connects borrows. It does not extend an owner's life.
- Elision covers methods that return a borrow of `&self`, and functions with one input reference.
- `T: 'static` allows owned data. `&'static T` is the literal and the static.
- If the lifetime spreads through every struct, store owned data or an index.

## Trap

Writing `'static` on a reference to silence an error. That promises the data is in the binary (or leaked) for the process lifetime. The usual fix is to tie the output to the input with `'a`, or to own the data.

Cloning a `String` at every call also silences the error, and sometimes that is the API you wanted. Name which one you chose in `my-notes.md`.

## Drill

Implement `fn first_word(s: &str) -> &str` with no lifetime written, and confirm it compiles.

Then `fn pick<'a>(prefer_left: bool, left: &'a str, right: &'a str) -> &'a str`.

Then a struct `Excerpt<'a> { text: &'a str }` and a method `fn text(&self) -> &str`.

Break `first_word` on purpose by returning `&String::from("hi")` and read the error. Put the function back.

## Sources

- https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html
- https://doc.rust-lang.org/reference/lifetime-elision.html
- https://doc.rust-lang.org/edition-guide/rust-2024/
- https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md
- https://doc.rust-lang.org/nomicon/subtyping.html
