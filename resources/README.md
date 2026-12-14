# Rust notes pack

Condensed lessons for someone who already programs. The long explanations stay in the books. This folder is the layer you turn into your own notes.

The lessons are the language, not a compiler snapshot. `rustc --version` is the compiler you have. A line that starts with `Since Rust 1.x` is syntax that compiler will reject if it is older. The concept around that line still holds. This repo's `Cargo.toml` sets an edition for the exercises. Edition 2024 needs Rust 1.85 or later.

These notes are original. The books and courses are linked from `00-source-map.md`. Read those for the full argument.

## How to take one lesson

1. Read the lesson.
2. In `my-notes.md`, write three lines in your own words: the rule, the trap, what the drill did.
3. Type the drill and run it. Read the compiler error through to the end before you edit.
4. Open the linked chapter only for the part that is still fuzzy.

Tell the tutor your main language when you know which comparisons you want. The course file `AGENTS.md` is waiting on that.

## Order

Pass A, the language: lessons 01 to 12.

Pass B, the practice: lessons 13 to 21.

Pass C, build something: lessons 22 to 24, then the CLI project in `AGENTS.md`.

Course exercises live in `src/bin/`. They are unsolved on purpose. Lesson 04 and lesson 05 sit next to `src/bin/01_ownership.rs`.

## Files

| | |
| --- | --- |
| Start here | this file |
| What to read, and when | `00-source-map.md` |
| Syntax you look up | `cheatsheet.md` |
| Short definitions | `glossary.md` |
| Your notebook | `my-notes.md` |
| Lessons | `lessons/01` through `lessons/24` |
| Runnable examples | `snippets/` |

Run the examples:

```bash
resources/check-snippets.sh
```

## Lesson list

| | Topic | Best long source |
| --- | --- | --- |
| 01 | Toolchain and Cargo | The Book ch. 1, Cargo book, edition guide |
| 02 | Types and values | The Book ch. 3, Comprehensive Rust day 1 |
| 03 | Control flow | The Book ch. 3 and ch. 6. Let chains and if-let guards are marked Since Rust |
| 04 | Ownership | The Book ch. 4 |
| 05 | Borrows, slices, strings | The Book ch. 4 |
| 06 | Structs, enums, match | The Book ch. 5 and ch. 6 |
| 07 | Option, Result, errors | The Book ch. 9, Effective Rust items 3, 4, 18 |
| 08 | Modules and crates | The Book ch. 7 |
| 09 | Collections | The Book ch. 8 |
| 10 | Generics and traits | The Book ch. 10, Effective Rust items 2, 10, 12 |
| 11 | Lifetimes | The Book ch. 10, Effective Rust item 14, pretzelhammer lifetime notes |
| 12 | Closures and iterators | The Book ch. 13, Effective Rust item 9 |
| 13 | Tests and docs | The Book ch. 11, rustdoc book |
| 14 | Smart pointers | The Book ch. 15 |
| 15 | Threads, channels, Send, Sync | The Book ch. 16, Comprehensive Rust concurrency morning |
| 16 | Async | The Book ch. 17, Tokio tutorial |
| 17 | Patterns and type-level tricks | The Book ch. 19 and ch. 20 |
| 18 | Macros | The Book ch. 20, Little Book of Rust Macros |
| 19 | Unsafe | The Book ch. 20, the Nomicon when you need it |
| 20 | Cargo for real projects | The Book ch. 14, Cargo book |
| 21 | Idioms | Effective Rust, Rust API Guidelines |
| 22 | Ecosystem | crates.io, docs.rs, the CLI book |
| 23 | Performance | The Rust Performance Book, Effective Rust item 20 |
| 24 | Fluency check | your notes |
