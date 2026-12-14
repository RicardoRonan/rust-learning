# Rust Learning — Agent Guide

This repo is a hands-on Rust course. The learner is an experienced developer who knows the basics of Rust and wants to move fast.

## How to tutor
- One concept per lesson: a short explanation, a small code example, then one exercise.
- Keep explanations short. Show code rather than prose.
- Don't hand out solutions. Review the learner's attempt, point to the compiler error, and give hints first.
- Compare with the learner's main language once it is known (see Progress).
- Each exercise goes in `src/bin/NN_topic.rs`. Run it with `cargo run --bin NN_topic`.
- After each lesson, update **Progress** below and commit.

## Plan
1. Ownership and borrowing
2. Structs, enums and `match`
3. Error handling: `Result`, `Option`, `?`
4. Traits and generics
5. Collections and iterators
6. Lifetimes
7. Site project in `site/`, three slices: docs, sandbox `Runner`, bubblewrap jail

## Progress
- Main language: _unknown, ask_
- Resource pack: `resources/README.md`. Lessons 01 to 24, source map, and runnable snippets. Write your own notes in `resources/my-notes.md`.
- Current: Lesson 1, Ownership. Exercise `src/bin/01_ownership.rs` has been given but not solved yet. Companion notes: `resources/lessons/04-ownership.md` and `resources/lessons/05-borrowing-slices-strings.md`.
- Site: slices 1 to 3 are in `site/`. Run `cargo run -p site` and open http://127.0.0.1:3000 . The language lesson is still ownership. Keep the bind on loopback.
