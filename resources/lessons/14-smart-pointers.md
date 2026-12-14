# 14. Smart pointers and interior mutability

Best long explanation: The Book, chapter 15.

Runnable notes: `resources/snippets/14_pointers.rs`.

## The map

| You need | Type |
| --- | --- |
| One owner, heap allocation, or a recursive type | `Box<T>` |
| Many owners, one thread | `Rc<T>` |
| Many owners, many threads | `Arc<T>` |
| Mutate through `&self`, one thread, runtime check | `RefCell<T>` |
| Mutate a `Copy` (or replace the whole value) through `&self` | `Cell<T>` |
| Mutate through sharing, many threads | `Mutex<T>` or `RwLock<T>` |
| Sometimes borrow, sometimes own | `Cow<'_, B>` |
| A non-owning pointer into an `Rc` / `Arc` graph | `Weak<T>` |

`Box<T>` is a unique pointer. `*b` and method calls deref to `T`. A recursive enum needs a `Box` so the type has a finite size:

```rust
enum List {
    Empty,
    Node(i32, Box<List>),
}
```

`Rc::clone(&rc)` increments a counter. It does not clone `T`. Prefer `Rc::clone(&rc)` over `.clone()` when you want that to be obvious. The last `Rc` dropped drops `T`. `Rc` is not `Send` or `Sync`.

`Arc` is the same counter with atomics, so the pointer may cross threads. `Arc<T>: Send + Sync` when `T: Send + Sync`.

`RefCell` moves the borrow rules to runtime. `borrow()` is the shared borrow. `borrow_mut()` is the exclusive borrow. A violation panics. `Cell` avoids the borrow flag: `get` copies `T: Copy`, `set` and `replace` swap the value.

The single-thread shared-and-mutable pattern is `Rc<RefCell<T>>`. The multi-thread pattern is `Arc<Mutex<T>>`. Lesson 15 for the lock.

## Cycles

`Rc` pointing at `Rc` in a loop never reaches a strong count of 0, so the memory stays. Break the cycle with `Weak`. `weak.upgrade()` returns `Option<Rc<T>>`.

## Deref and Drop

`Deref` is why `Box<T>`, `Rc<T>`, and `String` feel like the inner value at method call. The compiler inserts `*` as far as the target type. You implement `Deref` for a pointer type you own. You do not implement it to bolt methods onto a foreign type. That is an extension trait (a normal trait with methods), used sparingly.

`Drop::drop` runs when the owner is done. Lock guards, file handles, and join guards use it to release something even when the function returns early with `?`. That is RAII. You do not call `drop` as a method directly in the usual path. `std::mem::drop(guard)` ends a value early by taking ownership.

`Cow::Borrowed` holds `&B`. `Cow::Owned` holds the owned form. `to_mut` clones only when you write. It pays off when most callers only read.

## Write these down

- `Box` for unique heap ownership and recursive types.
- `Rc<RefCell<T>>` in one thread. `Arc<Mutex<T>>` across threads.
- `Rc::clone` clones the pointer. `.clone()` on `T` clones the data, when you have a `T`.
- `Weak` breaks `Rc` cycles.

## Trap

`RefCell` everywhere to avoid designing ownership. The panic moves to production. A single owner plus borrows (`&T`, `&mut T`) is the design to try first. Interior mutability is for a real shared cache, a graph, or a value inside `&self` that must change (a counter, a cache).

`Mutex` inside `Rc` does not make the pair thread-safe. The pointer has to be `Arc`.

## Drill

Build a `Rc<RefCell<Vec<i32>>>`, clone the `Rc`, push through one clone, and read through the other.

Then a two-node cycle of `Rc` and the same shape with `Weak` on the back edge. Print `Rc::strong_count`. The cycle keeps a count of 2 after the outer names are dropped only if you leak on purpose. Drop the outer `Rc`s in a block and print the count before and after the block so you can see the `Weak` version hit 0.

## Sources

- https://doc.rust-lang.org/book/ch15-00-smart-pointers.html
- https://doc.rust-lang.org/std/rc/struct.Rc.html
- https://doc.rust-lang.org/std/sync/struct.Arc.html
- https://doc.rust-lang.org/std/borrow/enum.Cow.html
- https://rust-unofficial.github.io/patterns/patterns/behavioural/raii.html
