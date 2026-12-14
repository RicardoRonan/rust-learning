# Source map

Read one primary source at a time. These lessons are the index and the short version. The pages below are the best explanations.

Local copies of the official docs come with the toolchain: `rustup doc` (this machine does not have `rustup` on `PATH`; the same books are on doc.rust-lang.org).

## Wave 1, while you do lessons 01 to 12

Do these together. The Book is the one to finish. The others are how you practice the same idea the same day.

| Resource | What it is best at | URL |
| --- | --- | --- |
| The Rust Programming Language ("the book") | The explanation to trust. Chapters 1 to 20 are the language. 2, 12, and 21 are projects. Written for people who already program. Tracks edition 2024. | https://doc.rust-lang.org/book/ |
| Rust by Example | The same ideas as short annotated programs, with a few exercises. Use it when a book chapter feels too wordy. | https://doc.rust-lang.org/rust-by-example/ |
| Comprehensive Rust | Google's course for engineers. Four fast days of fundamentals, then concurrency, bare metal, and an unsafe deep dive. Best second pass if you want a classroom pace. | https://google.github.io/comprehensive-rust/ |
| Rustlings | Tiny compile-fail exercises from the Rust project. `cargo install rustlings`, then `rustlings init`. MSRV 1.88. | https://rustlings.rust-lang.org/ |
| 100 Exercises to Learn Rust | Luca Palmieri's course. One concept, one tested exercise, about 100 times. Strong if you want a project-shaped path. | https://rust-exercises.com/100-exercises/ |
| Tour of Rust | A short interactive syntax tour. Optional first hour. | https://tourofrust.com/ |
| A half-hour to learn Rust | Amos's dense syntax tour. Optional, after lesson 03, if you want every piece of syntax on one page. | https://fasterthanli.me/articles/a-half-hour-to-learn-rust |
| Easy Rust | Slower, plain-language book. Useful when a chapter of the official book will not stick. | https://dhghomon.github.io/easy_rust/ |
| Compiler error index | One page per error code (`E0382`, `E0499`, `E0502`, `E0597`, `E0106`). Read the code in the compiler output, then open that page. | https://doc.rust-lang.org/error_codes/ |
| Rust Language Cheat Sheet | Ralf Biedert's one-site map of types, ownership, lifetimes, and threading. Lookup, after you have done the lesson. | https://cheats.rs/ |

The Book's shape, so you can jump:

| Chapters | You can write |
| --- | --- |
| 1 to 3 | Programs, types, control flow |
| 4 | Code that moves and borrows on purpose |
| 5 to 6 | Your own types |
| 7 to 9 | A split codebase that returns `Result` |
| 10 | Generics, traits, lifetimes |
| 11 to 14 | Tested code, a small CLI, Cargo |
| 13 | Iterator chains you trust |
| 15 to 17 | `Box` / `Rc` / `Arc`, threads, async |
| 18 to 20 | Trait objects, patterns, unsafe, macros |
| 21 | A threaded server, the capstone |

## Wave 2, lessons 13 to 21

Read these after the language feels usable, while you still have to think about every borrow.

| Resource | What it is best at | URL |
| --- | --- | --- |
| Effective Rust, David Drysdale (O'Reilly, 2024, free HTML) | 35 specific habits. The best "write it idiomatically" book. Item titles are listed in lesson 21. | https://effective-rust.com/ |
| Rust API Guidelines | The checklist for public library APIs. Naming, conversions, errors, docs. | https://rust-lang.github.io/api-guidelines/checklist.html |
| Rust Design Patterns | Short pattern pages (newtype, builder, RAII, strategy as a trait). Some pages are old. Prefer the API guidelines when they disagree. | https://rust-unofficial.github.io/patterns/ |
| Common Rust lifetime misconceptions | The best free notes on what lifetimes are. Read with lesson 11. | https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md |
| Tour of Rust's standard library traits | Pretzelhammer again. The trait-by-trait tour the Book does not have room for. Read with lesson 10. | https://github.com/pretzelhammer/rust-blog/blob/master/posts/tour-of-rusts-standard-library-traits.md |
| The Rust Reference | Rules, precisely. Use it when two explanations disagree. It is a reference, so it is a poor first read. | https://doc.rust-lang.org/reference/ |
| Edition guide, Rust 2024 | Every edition change, with migration notes. Lesson 01 is the short list. | https://doc.rust-lang.org/edition-guide/rust-2024/ |
| rustdoc book | How `///` examples, links, and `cargo doc` work. | https://doc.rust-lang.org/rustdoc/ |
| Cargo book | Workspaces, features, profiles, the resolver. Lesson 20 is the short list. | https://doc.rust-lang.org/cargo/ |
| std docs | The library you actually call. Read the module page, then one type's examples. | https://doc.rust-lang.org/std/ |

## Wave 3, pick by the program you are building

| Goal | Read | URL |
| --- | --- | --- |
| Async services | The Book ch. 17, then the Tokio tutorial. The async book is the Future and `Pin` layer under the tutorial. | https://tokio.rs/tokio/tutorial and https://rust-lang.github.io/async-book/ |
| CLI | The Rust CLI book, then lesson 22. Crates: `clap`, `anyhow`, `tracing`. | https://rust-cli.github.io/book/ |
| HTTP service | Zero to Production in Rust, Luca Palmieri. Paid. The best "a real service" book: tests, telemetry, SQL, deployment. | https://www.zero2prod.com/ |
| Systems programs, the standard library in depth | Programming Rust, 2nd ed., Blandy, Orendorff, Tindall (O'Reilly, 2021). Still the deep std book. Edition 2021, so check the edition guide when syntax differs. | O'Reilly |
| Projects from scratch (files, network, memory) | Rust in Action, Tim McNamara (Manning). Good project book. Examples have aged in places. Trust the Book if an example fights the compiler. | Manning |
| Embedded | The Embedded Rust Book. | https://docs.rust-embedded.org/book/ |
| "How do I parse JSON / walk files / talk HTTP" | The Rust Cookbook. Older, still a useful pattern index. Check docs.rs before you copy a crate version. | https://rust-lang-nursery.github.io/rust-cookbook/ |

## Wave 4, when the work needs it

Skip these until you have a reason. They are the best in their niche, and they are the wrong first book.

| You are about to | Read | URL |
| --- | --- | --- |
| Wrap unsafe in a safe API | The Rustonomicon. Then Comprehensive Rust's unsafe deep dive (marked early-stage on the site). | https://doc.rust-lang.org/nomicon/ |
| Check unsafe for undefined behavior | Miri, on nightly: `cargo +nightly miri run`. | https://github.com/rust-lang/miri |
| Write atomics or locks | Rust Atomics and Locks, Mara Bos. Free HTML, also O'Reilly. | https://marabos.nl/atomics/ |
| Own a linked structure or fight the borrow checker on a graph | Learn Rust With Entirely Too Many Linked Lists. | https://rust-unofficial.github.io/too-many-lists/ |
| Speed up a measured hot path | The Rust Performance Book. | https://nnethercote.github.io/perf-book/ |
| Write `macro_rules` that is more than a wrapper | The Little Book of Rust Macros (maintained fork). Then MacroKata. | https://veykril.github.io/tlborm/ and https://github.com/tfpk/macrokata |
| Write a derive macro | David Tolnay's proc-macro workshop. | https://github.com/dtolnay/proc-macro-workshop |
| Read expert library code, variance, FFI, API design | Rust for Rustaceans, Jon Gjengset (No Starch, 2021). The best advanced book. Some syntax is pre-2024. His Crust of Rust videos cover the same ground out loud. | No Starch. Videos: search "Crust of Rust" on Jon Gjengset's channel. |
| Call C | The Nomicon FFI chapter, Effective Rust items 34 and 35, and bindgen. | https://rust-lang.github.io/rust-bindgen/ |
| See every Rust book that exists | The Little Book of Rust Books. A catalogue. Pick from the waves above. | https://lborb.github.io/book/ |

## Paid books, in the order they pay off

1. Effective Rust. Free online too. Read it.
2. Zero to Production, if you are building a service.
3. Programming Rust, if you want the standard library and the memory model at book length.
4. Rust for Rustaceans, when safe Rust is comfortable and you want the type system and unsafe for real.
5. Rust Atomics and Locks, when you are writing synchronization, not just using `Mutex`.
6. Rust in Action, if you learn by building small systems and you will forgive dated snippets.

## Docs you keep open

| | URL |
| --- | --- |
| crates.io, the registry | https://crates.io/ |
| docs.rs, the docs Cargo builds for published crates | https://docs.rs/ |
| lib.rs, a second index for discovering crates | https://lib.rs/ |
| The Book | https://doc.rust-lang.org/book/ |
| std | https://doc.rust-lang.org/std/ |
| Release notes | https://doc.rust-lang.org/releases.html |

## What "best" means here

- The Book is the consensus first book. Official, current, written for working programmers.
- Comprehensive Rust is the best short course.
- Effective Rust is the best idiom book.
- The Nomicon is the best unsafe book, and a bad early book.
- Mara Bos is the best atomics book.
- Gjengset is the best advanced teacher, in the book and on video.
- Palmieri is the best "ship a service" teacher, in the exercise course and in Zero to Production.
