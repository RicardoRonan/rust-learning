# 23. Performance

Best long explanation: The Rust Performance Book, https://nnethercote.github.io/perf-book/ . Effective Rust item 20. Programming Rust when you want the representation of `String`, `Vec`, and traits at book length.

## Order of work

1. Write the clear version.
2. `cargo test`.
3. `cargo build --release` before any number you keep.
4. Find the function that dominates. Then change that function.

Dev builds are slow on purpose. Overflow checks, debug assertions, and little inlining. A dev timing will send you into the wrong function.

Release still does bounds checks. Integer overflow wraps unless you set `overflow-checks = true`. `debug_assert!` is gone. `assert!` stays.

## Measure

`criterion` is the usual benchmark harness. `divan` is a newer one with less boilerplate. Both are dev-dependencies.

```bash
cargo install flamegraph
cargo flamegraph --bin your_bin -- --your-args
```

On Linux, `flamegraph` uses `perf`. The perf book shows how to read the picture. A sampling profiler (`samply`, `perf`) beats a guess.

A microbenchmark of a function that the compiler deletes is a 0 ns lie. Use the result (`std::hint::black_box` is the usual way to keep it).

## What usually costs

Allocation and copying large owned trees. `clone` of a `String` or a `Vec` of structures. Formatting (`format!`, `println!`) in a tight loop. Lock contention. A blocking call on an async worker (lesson 16).

Cheap, and fine until a profile says otherwise:

- `clone` of a `Copy` type, or of a small struct.
- An iterator chain. It monomorphizes and often matches a hand-written loop. It can be faster, because the compiler sees the bounds checks.
- A `&str` parameter instead of a `String` you immediately borrow again.

Habits that help before you profile, because they also make the code honest:

- `Vec::with_capacity` when you know the length.
- Build one `String` with `push_str` instead of `+` in a loop. `+` takes ownership and can reallocate each time.
- Borrow in the hot path (`&[T]`, `&str`). Own at the boundary where you store.
- `sort_unstable` when you do not need a stable sort.
- Release profile with `lto = "thin"` once, for the binary you ship, and keep it if the time moved. Lesson 20.

`Box<dyn Trait>` is an indirect call and blocks inlining across that call. Generics monomorphize and inline. Switch a hot call to a generic when the profile shows the indirect call and the set of types is small. Leave `dyn` on the cold edge, where a plugin or a heterogeneous list is the point.

## Representations, so the costs are not magic

`String` and `Vec<T>` are three words: pointer, length, capacity. Moving them copies the three words, not the buffer. `clone` copies the buffer.

`&str` and `&[T]` are two words: pointer and length.

`&dyn Trait` is two words: data and vtable.

`Option<&T>` is the same size as `&T`, because the null pointer represents `None` (null pointer optimization). `Option<i32>` is larger than `i32`, because `i32` uses every bit pattern.

`Result` and `enum` are the largest variant plus a discriminant, with niches reused when a variant has a spare bit pattern.

## Write these down

- Time release builds. Profile before you rewrite.
- A move of a `Vec` is three words. A `clone` copies the items.
- Iterators are the default. Index loops when the access pattern needs them.
- Capacity, borrowing, and "format outside the loop" are the early wins that survive contact with a profiler.

## Trap

`unsafe` and `get_unchecked` to delete a bounds check you have not measured. The check is rarely the program. A wrong index is undefined behavior. Item 20 and lesson 19 agree.

Caching everything in a `RefCell` or a `Mutex` because allocation showed up once. Measure the allocation first. A better shape (borrow the input, reuse one `Vec` with `clear`) often removes it.

## Drill

Write two functions that build a `String` of the numbers `0..10_000` separated by commas. One uses `+` in a loop. One uses `with_capacity` and `push_str`. Time them with `cargo build --release` and `std::time::Instant` in a scratch binary, or with `criterion` if you already added it. Keep the faster one only if the times differ by enough that you can see it twice.

## Sources

- https://nnethercote.github.io/perf-book/
- https://effective-rust.com/
- https://doc.rust-lang.org/std/hint/fn.black_box.html
- https://docs.rs/criterion
- https://docs.rs/divan
