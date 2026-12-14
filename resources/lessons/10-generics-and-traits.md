# 10. Generics and traits

Best long explanation: The Book, chapter 10, first two thirds. Effective Rust items 2, 5, 10, 12, and 13. Pretzelhammer's trait tour: https://github.com/pretzelhammer/rust-blog/blob/master/posts/tour-of-rusts-standard-library-traits.md

Runnable notes: `resources/snippets/10_traits.rs`.

## Generics

A generic function is compiled once per concrete type you use (monomorphization). The call is a static call. The binary contains a copy of the function for `i32` and another for `String` if you used both.

```rust
fn bigger<'a, T: PartialOrd>(a: &'a T, b: &'a T) -> &'a T {
    if a > b { a } else { b }
}
```

`where` clauses are the same bounds, easier to read when there are several:

```rust
fn dump<T>(value: &T)
where
    T: std::fmt::Debug,
{
    println!("{value:?}");
}
```

Const generics put a value in the type:

```rust
fn zeros<const N: usize>() -> [i32; N] {
    [0; N]
}
```

`T: Sized` is implicit. `T: ?Sized` allows `str`, `[u8]`, and `dyn Trait`, which you then hold behind a reference. Lesson 17.

## Traits

A trait is behavior. Implementing it for a type promises the methods.

```rust
trait Summary {
    fn summarize(&self) -> String;

    fn headline(&self) -> String {
        format!("summary: {}", self.summarize())
    }
}
```

A default method (`headline`) means implementors only have to write `summarize`.

Static dispatch, caller picks the type:

```rust
fn print_summary(item: &impl Summary) {
    println!("{}", item.summarize());
}
```

`impl Summary` in argument position is a generic with a bound. `impl Summary` in return position hides one concrete type. The function body returns one type, and the caller cannot name it. That is how `async fn` and many iterators are written.

Dynamic dispatch:

```rust
fn print_boxed(item: &dyn Summary) {
    println!("{}", item.summarize());
}
```

`&dyn Summary` is a fat pointer: the data address and a vtable address. The trait must be object-safe: methods are not themselves generic, and they do not return `Self` by value. `async fn` in a trait (stable since Rust 1.75) is statically dispatched. A `dyn` of that trait needs an explicit boxed future. The async lesson points at the usual workaround.

## Traits you will implement or bound on

| Trait | Role |
| --- | --- |
| `Debug` | `{:?}`. Derive it |
| `Display` | `{}` for users. Write it by hand |
| `Clone`, `Copy` | Duplicate. `Copy` requires `Clone` |
| `PartialEq`, `Eq` | Equality. Derive when every field compares |
| `PartialOrd`, `Ord` | Ordering. Sort keys want `Ord` |
| `Hash` | `HashMap` keys, with `Eq` |
| `Default` | A zero value. `unwrap_or_default` |
| `From`, `Into` | Infallible conversion. Implement `From`. `Into` comes free |
| `TryFrom`, `TryInto` | Fallible conversion |
| `AsRef<T>`, `AsMut<T>`, `Borrow<T>` | Cheap reference conversions. `AsRef<str>` accepts `String` and `&str` |
| `Deref`, `DerefMut` | Smart-pointer dereference. Rarely implement it for a new container |
| `Drop` | Destructor |
| `Iterator`, `FromIterator`, `Extend` | Lesson 12 |
| `Error` | Lesson 07 |
| `Send`, `Sync` | Lesson 15 |
| `Fn`, `FnMut`, `FnOnce` | Lesson 12 |
| `Read`, `Write` | Byte streams. The trait must be in scope |

`From<T> for U` gives you `Into<U> for T`. Implement `From`, not both.

## Coherence

You can implement a trait for a type when your crate defined the trait or the type. You cannot implement `Display` for `Vec<T>`, because both are foreign. A newtype in your crate can: `struct Labels(Vec<String>);` then `impl Display for Labels`. Lesson 17.

One impl applies. A blanket impl such as `impl<T: Display> ToString for T` is why a second `ToString` impl on your type will conflict. Read the error. It names both impls.

## Associated types

`Iterator` has `type Item`. Each impl picks one `Item`. A generic trait parameter (`From<T>`) is for many impls of the same trait on one type, one per `T`. Use an associated type when one impl has one answer (`Item`, `Error`).

## Write these down

- Bounds state what the function actually does (`T: Ord` if it sorts).
- `impl Trait` arguments are static dispatch. `dyn Trait` is a vtable.
- Implement `From`. Derive `Debug`, `Clone`, `PartialEq`.
- The orphan rule is why newtypes exist, besides making illegal values hard to build.

## Trap

A trait with twenty required methods. One required method and default methods for the rest (Effective Rust item 13).

`Deref` on a wrapper so it pretends to be the inner collection. That hides the newtype and surprises method resolution. Implement the methods you mean, or `AsRef`.

## Drill

Write a trait `Area { fn area(&self) -> f64; }` and implement it for a `Circle` struct and a `Rect` struct. Write `fn total<T: Area>(shapes: &[T]) -> f64` and a second function that takes `&[Box<dyn Area>]`. A single value can use `item: &impl Area`. `impl Trait` does not nest inside the slice. Call both functions. The shapes are in `snippets/10_traits.rs`.

## Sources

- https://doc.rust-lang.org/book/ch10-00-generics.html
- https://doc.rust-lang.org/book/ch10-02-traits.html
- https://doc.rust-lang.org/book/ch20-02-advanced-traits.html
- https://github.com/pretzelhammer/rust-blog/blob/master/posts/tour-of-rusts-standard-library-traits.md
