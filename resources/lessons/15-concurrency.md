# 15. Concurrency

Best long explanation: The Book, chapter 16. Comprehensive Rust, concurrency morning (threads, channels, `Send` and `Sync`, shared state). Atomics, when you get there: https://marabos.nl/atomics/

Runnable notes: `resources/snippets/15_threads.rs`.

## Threads

`std::thread::spawn` runs a closure on a new thread and returns a `JoinHandle`. The closure is `'static` and `Send`, because the thread can outlive the caller. `move` the data in.

```rust
let handle = std::thread::spawn(move || {
    2 + 2
});
let n = handle.join().expect("thread panicked");
```

`join` returns `Result`. `Err` means the thread panicked. The payload is the panic value.

`std::thread::scope` joins every spawned thread before it returns, so those threads may borrow local data:

```rust
let mut v = vec![1, 2, 3];
std::thread::scope(|s| {
    s.spawn(|| {
        v.push(4);
    });
});
assert_eq!(v, vec![1, 2, 3, 4]);
```

Use `scope` when the work is "parallel, then continue here". Use `spawn` when the thread has its own lifetime.

## Channels

`std::sync::mpsc::channel` is many producers, one consumer. `Sender` is `Clone`. `Receiver` is not. `send` returns `Err` when the receiver is gone. `recv` blocks. `try_recv` does not.

```rust
let (tx, rx) = std::sync::mpsc::channel();
let tx2 = tx.clone();
std::thread::spawn(move || tx2.send(1).unwrap());
std::thread::spawn(move || tx.send(2).unwrap());
let mut got = vec![rx.recv().unwrap(), rx.recv().unwrap()];
got.sort();
assert_eq!(got, vec![1, 2]);
```

`sync_channel(n)` bounds the queue. A send blocks when the queue is full. That is backpressure.

A channel is the first design. The message owns its data. The threads share no mutable memory.

## Shared state

`Mutex<T>` allows one lock holder. `lock` returns `Result<MutexGuard<T>, PoisonError<_>>`. Poison means a holder panicked while holding the lock. The data may be mid-update.

- `lock().expect("...")` when a poisoned lock is a bug and the thread should die.
- `lock().unwrap_or_else(|e| e.into_inner())` when you have decided the data is still usable.

The guard unlocks in `Drop`. Keep the guard in a small scope. An `await` while holding `std::sync::Mutex` is the async lesson's problem.

`RwLock<T>` allows many readers or one writer. It is the right lock when reads dominate and the critical section is long enough to matter. It can deadlock if a reader tries to upgrade by taking the write lock while still holding the read lock. Take the write lock on its own.

Lock ordering: if two mutexes can be held together, every thread takes them in the same order.

`AtomicBool`, `AtomicUsize`, and `Ordering` are the low-level tools. `Relaxed`, `Acquire`, `Release`, and `SeqCst` are not interchangeable. Use `Mutex` until you have Mara Bos's book open and a measured reason.

`rayon` is the crate for data-parallel iterators: `v.par_iter().map(...).sum()`. Add it when a slice computation should use the cores and the body is `Send`.

## Send and Sync

`Send`: this value may move to another thread.

`Sync`: `&T` may be shared across threads. The usual statement is: `T: Sync` means `&T: Send`.

| Type | Send | Sync |
| --- | --- | --- |
| `i32`, `String`, `Vec<T>` where `T: Send` | yes | yes, if the elements are |
| `&T` | when `T: Sync` | when `T: Sync` |
| `&mut T` | when `T: Send` | when `T: Sync` |
| `Rc<T>`, `*const T`, `*mut T` | no | no |
| `RefCell<T>`, `Cell<T>` | when `T: Send` | no |
| `Mutex<T>`, `RwLock<T>` | when `T: Send` | when `T: Send` |
| `Arc<T>` | when `T: Send + Sync` | when `T: Send + Sync` |

`Mutex<T>` is `Sync` when `T` is only `Send`, because the lock lets you move access to `T` between threads one at a time. `Rc<RefCell<T>>` stays on one thread. `Arc<Mutex<T>>` is the shared mutable value across threads.

A data race is two threads touching the same memory, at least one writing, with no synchronization. Safe Rust rejects that program. A race condition in the ordinary sense (two legal orders, one of them wrong for your protocol) still compiles. Channels and a lock order are how you make the protocol obvious.

## Write these down

- Own the data in the message, or borrow it inside `thread::scope`.
- `spawn` needs `'static + Send`. `scope` joins before returning.
- `Mutex` poison is a `Result`. The guard unlocks on drop.
- `Arc` is the pointer. `Mutex` is the mutual exclusion. You usually want both.

## Trap

Cloning a huge structure into each thread to satisfy `'static`, when `scope` could have borrowed it, or when `Arc` could have shared one allocation.

Locking in the order `a` then `b` on one thread and `b` then `a` on another. Pick an order and write it next to the mutexes.

## Drill

Spawn two threads inside `thread::scope`. Each adds its index to a shared `Mutex<i32>` a thousand times. Assert the total.

Then the same counts over a channel: each thread sends its sum, the main thread adds the two messages. No mutex.

## Sources

- https://doc.rust-lang.org/book/ch16-00-concurrency.html
- https://doc.rust-lang.org/std/thread/fn.scope.html
- https://doc.rust-lang.org/std/sync/mpsc/fn.channel.html
- https://google.github.io/comprehensive-rust/concurrency.html
- https://marabos.nl/atomics/
- https://docs.rs/rayon
