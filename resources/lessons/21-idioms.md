# 21. Idioms

Best long explanation: Effective Rust, all 35 items, free at https://effective-rust.com/ . The API checklist: https://rust-lang.github.io/api-guidelines/checklist.html

This page is a cue sheet so you know which item to open. The prose is his. The one-line cue under each title is the note to write in `my-notes.md` after you read the item.

Direct pages that are easy to lose:

- Item 1 https://effective-rust.com/use-types.html
- Item 3 https://effective-rust.com/transform.html
- Item 4 https://effective-rust.com/errors.html
- Item 9 https://effective-rust.com/iterators.html
- Item 29 https://effective-rust.com/clippy.html

## Types

1. Use the type system to express your data structures. States are enums. Fields that cannot occur together do not share a struct.
2. Use the type system to express common behavior. Traits for shared behavior. Function pointers only when there is no captured state.
3. Prefer `Option` and `Result` transforms over explicit `match`. `map`, `and_then`, `?`, `unwrap_or`. Match when the arms differ for real.
4. Prefer idiomatic error types. Libraries expose a typed `Error`. Applications may use `anyhow`.
5. Understand type conversions. `From` and `TryFrom` for conversions. `as` for primitive casts you accept. Deref coercion is separate and automatic.
6. Embrace the newtype pattern. One private field, a different type, and a legal place to impl a foreign trait.
7. Use builders for complex types. Chain the options. `build` returns `Result` when the combination can be illegal.
8. Familiarize yourself with reference and pointer types. `&`, `&mut`, `Box`, `Rc`, `Arc`, raw pointers, fat pointers. Lessons 05 and 14.
9. Consider using iterator transforms instead of explicit loops. Keep the index loop when you need neighbors or two mutable slots.

## Traits

10. Familiarize yourself with standard traits. Derive `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash`, `Default` when they are true. Write `Display` and `From` yourself.
11. Implement `Drop` for RAII. The guard releases the resource on every exit, including `?`.
12. Understand the trade-offs between generics and trait objects. Generics monomorphize. `dyn Trait` is a fat pointer and a vtable, and the trait must be object-safe.
13. Use default implementations to minimize required trait methods. One required method, defaults for the rest.

## Concepts

14. Understand lifetimes. They connect borrows. Lesson 11, then his chapter, then pretzelhammer.
15. Understand the borrow checker. One writer or many readers, ending at the last use. Shrink the borrow, own the data, or store an index.
16. Avoid writing unsafe code. Stay safe until FFI or a measured hole forces the issue. Then wrap it. Lesson 19.
17. Be wary of shared-state parallelism. Channels first. A mutex with a documented lock order when you share.
18. Don't panic. `panic` for a bug. `Result` for a failure the caller handles. `expect` names the invariant.
19. Avoid reflection. `Any` and error downcasts exist. An enum is the tool when you know the set.
20. Avoid the temptation to over-optimize. Time a release build. A `clone` of a small value is fine. Lesson 23.

## Dependencies

21. Understand what semantic versioning promises. After 1.0, minor adds and major breaks. `0.y` may break on minor. Cargo's `^` follows that.
22. Minimize visibility. Private, then `pub(crate)`, then `pub` when an external caller exists.
23. Avoid wildcard imports. Bring the trait you need (`use std::io::Write`). A glob hides the source of a name.
24. Re-export dependencies whose types appear in your API. Callers should not have to hunt the `Cargo.toml` to name a return type.
25. Manage your dependency graph. `cargo tree`. Prefer crates you can read. You ship every dependency.
26. Be wary of feature creep. Features are additive. Name them for a capability.

## Tooling

27. Document public interfaces. `///` on public items. Examples in a library are tests.
28. Use macros judiciously. `macro_rules` for a small pattern. A derive for a boring impl. A function when it typechecks.
29. Listen to Clippy. `cargo clippy -- -D warnings` once the crate is clean, then in CI.
30. Write more than unit tests. Unit tests, integration tests on the public API, doc tests, and an example.
31. Take advantage of the tooling ecosystem. rustfmt, clippy, rust-analyzer, Miri for unsafe, `cargo audit` or `cargo deny` for the graph.
32. Set up CI. Format, clippy, test, on the `rust-version` you claim.

## Beyond std

33. Consider making library code `no_std` compatible. `core`, and `alloc` if you need `Vec`. Worth it when the crate does not need the OS. A CLI stays on `std`.
34. Control what crosses FFI boundaries. `CString`, explicit lengths, lifetimes on borrowed C memory. Lesson 19.
35. Prefer bindgen to manual FFI mappings. Generate the C declarations. Write the safe wrapper yourself. https://rust-lang.github.io/rust-bindgen/

## API guidelines, the short list

The checklist is the authority. These are the rows you will hit first:

- Names: `snake_case` functions and modules, `CamelCase` types and traits, `SCREAMING_SNAKE_CASE` constants.
- Conversion methods follow `from`, `try_from`, `as_`, `to_`, `into_`.
- A function that only reads takes `&str` or `&[T]` or `impl AsRef<str>`. A function that stores takes ownership (`String`, `impl Into<String>`).
- Constructors are `new`, fallible ones `try_new`.
- Public types implement `Debug`.
- Errors implement `std::error::Error` and `Display`, and they keep the source error.
- Docs have a one-line summary and an example on anything non-obvious.

## Write these down

Pick five items that surprised you and copy the title plus your own sentence. That is the drill. A full reread of all 35 in one sitting is how the book blurs.

## Trap

Treating this list as a style tool that forbids index loops, `clone`, and `unwrap` in tests. Item 9, item 18, and item 20 have exceptions. Read the item before you "fix" working code to match a slogan.

## Drill

Run `cargo clippy --all-targets -- -D warnings` on this repo. Fix what it reports, or write down why you are leaving it.

Then read items 1, 3, 6, and 18 online. Those four change how lesson 06 and lesson 07 feel.

## Sources

- https://effective-rust.com/
- https://rust-lang.github.io/api-guidelines/checklist.html
- https://rust-unofficial.github.io/patterns/
