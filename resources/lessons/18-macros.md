# 18. Macros

Best long explanation: The Book, chapter 20, the macros section. Then The Little Book of Rust Macros: https://veykril.github.io/tlborm/ . Exercises: https://github.com/tfpk/macrokata . Derive macros: https://github.com/dtolnay/proc-macro-workshop

Effective Rust item 28: use macros judiciously.

Runnable notes: `resources/snippets/18_macros.rs`.

## Declarative macros

`macro_rules!` matches a pattern of tokens and pastes a template.

```rust
macro_rules! say {
    ($msg:expr) => {
        println!("say: {}", $msg)
    };
}
```

Fragment types you will see: `expr`, `ident`, `ty`, `pat`, `stmt`, `block`, `item`, `tt`, `literal`, `path`, `vis`, `lifetime`, `meta`.

`tt` is one token tree, the escape hatch. Repetition is `$( ... )*`, `+`, or `?`, with a separator:

```rust
macro_rules! list {
    ($($x:expr),* $(,)?) => {{
        let mut v = Vec::new();
        $(v.push($x);)*
        v
    }};
}
```

`$(,)?` allows a trailing comma.

Hygiene: a `let` introduced inside the macro does not collide with a `let` at the call site, and it does not capture the caller's local unless you pass that local in. That is the opposite of a C preprocessor macro.

`vec!`, `println!`, `format!`, `matches!`, `dbg!`, `todo!`, `cfg!`, `include_str!`, `concat!`, `stringify!`, `env!` are the ones you call. `dbg!(expr)` prints the file, line, and value, and returns the value.

Since Rust 1.85, edition 2024, `expr` also matches `const` and `_` expressions, and a macro metavariable with no fragment specifier is a hard error. Write `$x:expr`, not `$x`. On an older edition, still write the fragment specifier. That is the concept: say what kind of token you accept.

## Procedural macros

A procedural macro is a Rust program that runs at compile time on a token stream and returns a token stream. It lives in a separate crate:

```toml
[lib]
proc-macro = true
```

Three kinds:

| Kind | You write | Example |
| --- | --- | --- |
| Derive | `#[derive(Serialize)]` | `serde` |
| Attribute | `#[tokio::main]` | `tokio` |
| Function-like | `sql!(...)` | embedded SQL crates |

`syn` parses tokens into a syntax tree. `quote` builds tokens back. You do not need either for `macro_rules`.

## When a macro is the tool

Use one when a function cannot see the tokens or the type names: implementing a trait for a list of types, or generating a builder. Logging macros often format a message only when that log level is enabled. `dbg!` always evaluates its argument and returns it.

Use a function, a generic, or a trait when the type system can say it. Those are easier to debug, to document, and to step through.

## Write these down

- `macro_rules` for small local patterns. Derive macros for "implement this trait from the fields".
- Hygiene keeps macro locals local.
- The compiler errors point at the expansion. `cargo expand` (a crate you install) prints the expansion when you are lost.

## Trap

A macro that builds an API you could have written as a generic function. The next reader cannot "go to definition" in the same way, and rust-analyzer's help is weaker.

Forgetting `$(,)?` and then fighting a trailing comma at the call site. Allow it.

## Drill

Write `macro_rules! min_of` that takes two expressions and returns the smaller `Ord` value, evaluating each expression once (bind them to locals inside the macro). Call it with `min_of(1, 2)` and with a trailing form of three values if you want a repetition exercise.

Then open one `serde` derive in docs.rs and notice you did not write the impl.

## Sources

- https://doc.rust-lang.org/book/ch20-05-macros.html
- https://doc.rust-lang.org/reference/macros-by-example.html
- https://veykril.github.io/tlborm/
- https://github.com/tfpk/macrokata
- https://github.com/dtolnay/proc-macro-workshop
- https://docs.rs/serde
