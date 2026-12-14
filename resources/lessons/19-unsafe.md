# 19. Unsafe

Best long explanation: The Book, chapter 20, the unsafe section, for the boundary. The Rustonomicon, when you are writing a safe wrapper: https://doc.rust-lang.org/nomicon/ . Comprehensive Rust's unsafe deep dive is a second course and the site marks it as still early.

Runnable notes: `resources/snippets/19_unsafe.rs` uses only safe `get`, then one `unsafe` block around `get_unchecked` after a length check.

## The contract

Safe Rust has a guarantee: if every `unsafe` block in the program, including dependencies, upholds its contract, safe code has no undefined behavior.

Undefined behavior includes a dangling pointer, a use after free, an out-of-bounds access, a data race, an invalid value in a primitive (`bool` other than 0 or 1, a dangling reference), and breaking the aliasing rule on `&mut T`.

`unsafe` does not turn off the borrow checker. It lets you do five things the checker cannot prove:

- Dereference a raw pointer (`*const T`, `*mut T`).
- Call an `unsafe` function or method.
- Implement an `unsafe` trait.
- Access or mutate a mutable `static`.
- Read a field of a `union`.

Since Rust 1.85, edition 2024 adds syntax around the same idea. The five capabilities above are older than that:

- `extern` blocks are `unsafe extern`.
- `#[unsafe(no_mangle)]`, `#[unsafe(export_name = "...")]`, `#[unsafe(link_section = "...")]`.
- Inside an `unsafe fn`, each unsafe operation still sits in its own `unsafe` block. The lint is `unsafe_op_in_unsafe_fn`.
- `&STATIC` where the static is `static mut` is a deny-by-default error. Read it through a raw pointer, inside `unsafe`, or replace `static mut` with a `Mutex` or an `UnsafeCell` behind a documented lock.

`std::env::set_var` is `unsafe` for a similar reason: the process environment is shared with C and is not synchronized.

## Two placements

An `unsafe` block inside a safe function: the function checks the precondition, then does the operation. Callers stay in safe code. This is the shape of a safe abstraction. `Vec::get` checks and returns `Option`. `get_unchecked` is `unsafe` and the caller promises the index is in range.

An `unsafe fn`: the caller makes the promise. The promise goes in a doc comment under a `Safety` heading. Write the condition that must be true, not a restatement of the operation.

```rust
/// # Safety
/// `index` must be less than `data.len()`.
unsafe fn at(data: &[i32], index: usize) -> i32 {
    unsafe { *data.get_unchecked(index) }
}
```

Raw pointers have no lifetime. Null is a valid pointer value and an invalid thing to dereference. `&T` and `&mut T` are never null. Create a reference only when the aliasing and lifetime rules already hold. The nomicon's conversions chapter is the procedure. The lesson stops at the boundary on purpose.

`Send` and `Sync` are `unsafe` traits when you implement them by hand. The impl claims a threading fact. A wrong impl is undefined behavior later, in safe code, which is the worst kind. Prefer the automatic impls.

## Checking

Miri interprets MIR and flags a lot of undefined behavior. It needs nightly.

```bash
cargo +nightly miri run
```

This machine may not have nightly. Use Miri before you publish an `unsafe` block you wrote. It will not prove you are done.

`cargo-geiger` counts `unsafe` in dependencies. It is a survey, not a verdict.

## Write these down

- `unsafe` is a proof you take over, in a marked region.
- Safe wrappers check. `unsafe fn` documents the check the caller must have done.
- `static mut` is the old tool. A `Mutex` or a channel is the usual replacement.
- Read the nomicon when you are about to write the wrapper. Read Mara Bos before you write an atomic.

## Trap

"I will just use `unsafe` to silence the borrow checker." The checker is reporting a real alias or a real lifetime. Silencing it with a raw pointer keeps the bug and names it undefined behavior. Change the design (own, index, scope the borrow) unless you can write the safety comment honestly.

Casting a pointer to a reference and holding that reference while you also mutate the memory through another path. The moment the reference exists, the aliasing rules apply.

## Drill

Write the safe function `fn first(data: &[i32]) -> Option<i32>` using `get`.

Then the `unsafe fn` in this lesson, call it only after an `if index < data.len()`, and add a `Safety` comment you believe.

Read one nomicon page, "Meet Safe and Unsafe", and write two sentences in `my-notes.md`: what `unsafe` means, and what it does not switch off.

## Sources

- https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html
- https://doc.rust-lang.org/nomicon/
- https://doc.rust-lang.org/edition-guide/rust-2024/
- https://github.com/rust-lang/miri
- https://doc.rust-lang.org/std/primitive.slice.html#method.get_unchecked
