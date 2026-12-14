# 16. Async

Best long explanation: The Book, chapter 17, for the language. The Tokio tutorial, for a runtime you can ship: https://tokio.rs/tokio/tutorial . The async book, for `Future` and `Pin`: https://rust-lang.github.io/async-book/

Comprehensive Rust, concurrency afternoon, for the pitfalls: blocking, `Pin`, async traits, cancellation.

Runnable notes: `resources/snippets/16_async_lazy.rs` shows that an `async fn` does no work until polled. A Tokio program needs the dependency, so it stays in this lesson and is not part of `check-snippets.sh`.

## The state machine

`async fn` returns a `Future`. The future is a state machine. Calling the function builds it. Nothing runs.

`.await` polls that future and yields at that point so other tasks can run. `.await` is legal inside `async fn` and `async` blocks. Since Rust 1.85 it is also legal in async closures.

```rust
async fn double(n: i32) -> i32 {
    n * 2
}

fn main() {
    let fut = double(21);
    // fut has not run.
    let _ = fut;
}
```

A runtime polls futures to completion. `Future::poll` takes `Pin<&mut Self>` and a context, and returns `Poll::Pending` or `Poll::Ready(value)`. You rarely call `poll` yourself.

## Tokio

Tokio is the runtime to learn. `async-std` exists and is no longer the default choice in new material.

```bash
cargo add tokio --features rt-multi-thread,macros
```

```rust
#[tokio::main]
async fn main() {
    let (a, b) = tokio::join!(double(2), double(3));
    assert_eq!((a, b), (4, 6));
}
```

`#[tokio::main]` starts a multi-thread runtime and blocks the main thread on the future.

`tokio::spawn` runs a task concurrently. The future must be `Send` on the multi-thread runtime, and `'static`, same idea as `thread::spawn`. `tokio::join!` waits for all. `tokio::select!` waits for the first.

`tokio::sync::mpsc` is the async channel. `std::sync::mpsc::recv` blocks the worker thread. Use the Tokio channel inside async code, or `recv` inside `spawn_blocking`.

## What not to do on a worker thread

The runtime has a small set of worker threads. A blocking call stalls every task on that worker.

- `std::thread::sleep` stalls. `tokio::time::sleep(...).await` yields.
- `std::fs` stalls. `tokio::fs` yields, or you wrap the std call in `tokio::task::spawn_blocking`.
- A long CPU loop stalls. `spawn_blocking`, or a regular thread, for CPU work.

`std::sync::MutexGuard` is not `Send`. A future that holds it across `.await` is not `Send`, and `tokio::spawn` will reject it. That rejection is useful. `tokio::sync::Mutex` can be held across `.await`. It is slower, and it can still deadlock if a task waits for a lock it already holds. Hold locks across `.await` only when the critical section includes the await on purpose.

## Cancellation

Dropping a future cancels it. `select!` drops the losing branches. Work after an `.await` might not run. Cleanup belongs in `Drop` (a guard), or in a branch that is cancellation-safe.

Tokio documents which methods are cancel-safe (`mpsc::Receiver::recv` is). Read that section before you `select!` on a read that consumes bytes into a local buffer. The tutorial's "select" chapter is the one.

## Pin

Some futures contain references into their own fields. Moving the future after polling would dangle those references. `Pin<&mut Fut>` is the contract that the future will not be moved. `.await` and `Box::pin` establish it.

Most types are `Unpin`: moving them while pinned is fine. Compiler-generated futures that borrow themselves are `!Unpin`. You can write a lot of async code without naming `Pin`. You read the async book's pin chapter when you store a future in a struct or write a manual `Future`.

## Async traits

Since Rust 1.75, `async fn` in a trait is stable. Callers use static dispatch (`impl Trait`, generics).

That method is not object-safe by itself, because it returns an `impl Future`. To pass the trait as `dyn`, box the future (`Pin<Box<dyn Future<Output = _> + Send>>`) or use the patterns in the Tokio docs for trait objects. The `trait-variant` crate can generate both shapes. Wait for that need.

Since Rust 1.85, edition 2024 puts `Future` and `IntoFuture` in the prelude. That same release put the `AsyncFn` traits in the prelude for every edition. On an older compiler, name `std::future::Future` yourself. `.await` is the same concept.

## Write these down

- `async fn` builds a future. A runtime polls it. `.await` is the yield point.
- Tokio for I/O. `spawn_blocking` for blocking and heavy CPU.
- Cancellation is drop. Guards clean up.
- `std` mutex guards stay on one side of `.await`.

## Trap

Wrapping every function in `async` when it does no I/O. A plain function is easier to test and can be called from either world. Make the edge async, where the I/O is.

Blocking inside `async fn` with `std::fs::read_to_string`. The function still "is async", and it still stalls a worker.

## Drill

Add Tokio to a scratch package (not necessarily this repo). `#[tokio::main]`, two `async fn` that sleep 10 ms and return numbers, `tokio::join!` them, print the sum.

Then `select!` between a 10 ms sleep and a 1 second sleep, and print which arm won. Drop the slow one by winning the race.

Read one page of the Tokio tutorial after that, the page on shared state, and write down where they use `Mutex`.

## Sources

- https://doc.rust-lang.org/book/ch17-00-async-await.html
- https://tokio.rs/tokio/tutorial
- https://rust-lang.github.io/async-book/
- https://google.github.io/comprehensive-rust/concurrency/async-pitfalls.html
- https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/ (async closures)
