# 24. Fluency

You are fluent enough to work when you can answer these out loud and point at the code that convinced you. Misses are a lesson number, not a score.

Write the misses at the bottom of `my-notes.md`. Re-read that lesson and redo its drill. Then do the CLI in `AGENTS.md`.

## Language

1. What is the owner of a `String`, and what runs when that owner goes out of scope? (04)
2. Why can you use an `i32` after assigning it to another binding, and not a `String`? (04)
3. When does a borrow end, and which error is two overlapping `&mut`? (05)
4. Why do reading functions take `&str` instead of `&String`? (05)
5. What does `len` count on a `String`? (05)
6. Why is an enum of three variants a better model than two booleans? (06, 21)
7. When is `panic` the right tool, and when is `Result`? (07)
8. What does `?` convert, and with which trait? (07)
9. Who can see a private function? (08)
10. When do you pick `HashMap` over `BTreeMap`? (09)
11. What is the difference between `impl Trait` and `dyn Trait`? (10)
12. What does a lifetime on a reference change about the owner? (11)
13. What does `T: 'static` allow besides string literals? (11)
14. Why does `for x in &v` compile when `for x in v` consumes `v`? (12)
15. Why did a `map` adapter appear to do nothing? (12)

## Practice

16. Where do integration tests live, and what can they call? (13)
17. When is `Rc<RefCell<T>>` the type, and when is `Arc<Mutex<T>>`? (14, 15)
18. Why is `thread::spawn`'s closure `'static`, and what does `thread::scope` change? (15)
19. Why is `Mutex<T>` `Sync` when `T` is only `Send`? (15)
20. What actually runs an `async fn`? (16)
21. What does dropping a future do? (16)
22. Why is a newtype different from a type alias? (17)
23. What does an `unsafe` block leave switched on? (19)
24. Why commit `Cargo.lock` in this repo? (20)
25. Which Effective Rust item told you to stop and profile? (21, 23)

## Build

26. Name the crate you would use for argv, for a binary's errors, and for JSON. (22)
27. What is the first command before you believe a timing? (23)

## Ready for the course project

You can start the CLI in `AGENTS.md` when:

- `01_ownership.rs` compiles and prints what the header asks.
- You have a `src/lib.rs` with one tested function (lesson 08 and 13).
- You can return `Result` from `main` with `?`.
- You have written notes, even short ones, for lessons 04, 05, 07, 10, and 11.

The project shape: a library function that does the work, tests for that function, and a `main` that parses arguments and prints. Chapter 12 of the Book is `minigrep` in `std` only. Lesson 22 is the same program with `clap` and `anyhow`.

## After this pack

Follow the wave in `00-source-map.md` that matches the job. The usual next reads:

- Finish any Book chapter you skipped. Chapter 12 and chapter 21 are the projects.
- Effective Rust, the items you did not open for lesson 21.
- Tokio's tutorial, if the CLI grows network I/O.
- The nomicon, the day you write a safe wrapper and not before.

## Drill

Answer 1 to 15 without looking. For each miss, open the lesson and write the sentence you wish had been in your notes. That sentence is the one to keep.
