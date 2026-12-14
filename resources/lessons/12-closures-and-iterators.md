# 12. Closures and iterators

Best long explanation: The Book, chapter 13. Effective Rust item 9: https://effective-rust.com/iterators.html

Runnable notes: `resources/snippets/12_iterators.rs`.

## Closures

A closure is an anonymous function that can use names from the scope around it. The compiler writes a unique struct for it and implements a `Fn` trait.

```rust
let add = |n: i32| n + 1;
assert_eq!(add(2), 3);
```

Capture is by reference when that is enough. `move` moves the captures in (Copy types are copied in).

| Trait | The closure |
| --- | --- |
| `FnOnce` | May be called once. It can consume a capture |
| `FnMut` | May be called many times and mutate captures |
| `Fn` | May be called many times through a shared borrow |

`Fn` implies `FnMut`. `FnMut` implies `FnOnce`. A bound of `FnOnce` accepts all three. Thread spawners ask for `FnOnce` because they call the closure once. `Iterator::map` asks for `FnMut`.

A closure that captures nothing can coerce to a function pointer, `fn(i32) -> i32`. Function pointers are one word and do not carry state. Use them when you are storing one of several plain functions. Use a trait or a closure when there is state.

`impl Fn(i32) -> i32` is how you return a closure that captured something. If it borrows local data, the lifetime shows up and you usually `move` an owned clone instead, or you inline the closure so it never has to be returned.

## Iterators

`Iterator` has one required method: `next(&mut self) -> Option<Self::Item>`. Everything else has a default.

Adapters (`map`, `filter`, `enumerate`, `zip`, `flat_map`, `take`, `skip`, `chain`, `inspect`, `cloned`, `copied`) return another iterator. They do no work until a consumer runs.

Consumers: `for`, `collect`, `sum`, `product`, `count`, `fold`, `reduce`, `for_each`, `any`, `all`, `find`, `position`, `min`, `max`, `nth`, `last`, `next`.

```rust
let sum: i32 = [1, 2, 3, 4]
    .into_iter()
    .filter(|n| n % 2 == 0)
    .map(|n| n * n)
    .sum();
assert_eq!(sum, 20);
```

`collect` needs a target type. `collect::<Vec<_>>()` lets the element type be inferred. `let v: Vec<_> = iter.collect();` does the same.

`for item in collection` is:

```rust
let mut iter = collection.into_iter();
while let Some(item) = iter.next() {
    let _ = item;
}
```

| You write | `Vec<T>` yields |
| --- | --- |
| `for x in vec` | `T`, and `vec` is moved |
| `for x in &vec` | `&T` |
| `for x in &mut vec` | `&mut T` |

`iter` is `&T`. `iter_mut` is `&mut T`. `into_iter` is the trait method `for` uses. On `&Vec<T>`, `into_iter` yields `&T`.

A `Result` adapter collects into a `Result`:

```rust
let parsed: Result<Vec<u32>, _> = ["1", "2", "3"]
    .into_iter()
    .map(|s| s.parse())
    .collect();
```

The first `Err` stops the collect.

## Write these down

- Adapters are lazy. A consumer runs them.
- `for x in &v` when you still need `v`.
- `move` on a closure that outlives the stack frame, especially threads.
- `FnOnce` is the widest bound.

## Trap

`map` used for a side effect, with the iterator dropped unused. Nothing runs. `for` or `for_each` is the consumer that means "do this".

`.clone()` inside `map` so the closure is `Fn` and not `FnOnce`. Sometimes you wanted `move` of an owned value once, outside the loop, not a clone per element.

An index loop is the right tool when the body needs the index and a neighbor, or it needs to mutate two positions. Item 9 says so. The iterator form is the right tool when you are filtering and transforming a sequence.

## Drill

From a `&[&str]`, build a `Vec<String>` of the items that are non-empty, trimmed, in one chain.

Then sum the even squares of `0..20` with `filter` and `map`.

Then a closure that captures a `String` with `move` and returns its length. Call the closure twice and confirm the `String` outside is no longer usable (the compiler will say it). Fix the experiment by capturing `&s` instead, and write down which bound that closure implements.

## Sources

- https://doc.rust-lang.org/book/ch13-00-functional-features.html
- https://doc.rust-lang.org/std/iter/trait.Iterator.html
- https://effective-rust.com/iterators.html
