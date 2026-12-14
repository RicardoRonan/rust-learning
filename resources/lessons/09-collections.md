# 09. Collections

Best long explanation: The Book, chapter 8.

Runnable notes: `resources/snippets/09_collections.rs`.

## Which one

| Type | Use |
| --- | --- |
| `Vec<T>` | Default sequence. Contiguous. `O(1)` index. Push is amortized `O(1)` |
| `VecDeque<T>` | Push and pop at both ends |
| `HashMap<K, V>` / `HashSet<T>` | Lookup by key. `K: Eq + Hash`. Iteration order is arbitrary |
| `BTreeMap<K, V>` / `BTreeSet<T>` | Sorted keys. `K: Ord`. Range queries |
| `BinaryHeap<T>` | Priority queue. `T: Ord` |
| `String` | A `Vec<u8>` that stays valid UTF-8 |

`LinkedList` is in `std`. `Vec` or `VecDeque` is the list you want. A linked list becomes interesting when the borrow checker is the subject, which is the Too Many Lists book, not everyday code.

## Vec

```rust
let mut v = Vec::with_capacity(8);
v.push(1);
let first: Option<&i32> = v.first();
let third: Option<&i32> = v.get(2);
let must = v[0]; // panics if empty
```

`v[i]` panics when `i` is out of range. `get` returns `Option`. Use `get` at a boundary you do not control.

`with_capacity` when you know the length. It avoids the geometric reallocations.

Useful methods: `len`, `is_empty`, `pop`, `extend`, `append`, `retain`, `dedup`, `sort`, `sort_unstable`, `binary_search` (the vector must be sorted), `windows`, `chunks`.

## HashMap

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert("a", 1);
let n = scores.get("a").copied().unwrap_or(0);
*scores.entry("a").or_insert(0) += 1;
```

`get` returns `Option<&V>`. `copied` turns `&i32` into `i32` because `i32: Copy`.

`entry` is one lookup for "insert a default, then mutate". `or_insert_with` runs the function only when the key is missing, so the default can allocate or query.

Keys are stored owned, or as a type that hashes. A `&str` key borrows. A `String` key owns. `entry` on a `HashMap<String, _>` wants an owned key or the `Borrow` implementation that `get` uses. `get` accepts `&str` for a `String` key. `entry` is pickier: you often `entry(key.to_owned())`, or you use the `hashbrown` entry APIs later. For the notes, `get` plus `insert` is fine, and `entry` is what you want when the key is already owned.

Iteration order is not insertion order. `BTreeMap` iterates in key order.

`HashMap` uses a random hasher by default (`RandomState`) so collision attacks are harder. It is still not a cryptographic structure.

## Strings as collections

`String` grows like `Vec<u8>` and refuses to become invalid UTF-8. `push`, `push_str`, `replace_range`. Lesson 05 for the borrow side.

`split_whitespace`, `lines`, `split`, `trim` return iterators of `&str` borrowing the original.

## Write these down

- `Vec` unless you have a reason.
- `get` at the edges, `[]` when the index is your own invariant.
- `entry` when the next step is "ensure a value, then update it".
- `HashMap` order is arbitrary. `BTreeMap` when order or ranges matter.

## Trap

`for item in vec` moves the elements out, and you cannot use `vec` afterwards. `for item in &vec` borrows. Collecting a new `Vec` because a borrow was inconvenient is sometimes the right split of the program, and sometimes a clone in disguise. Look at who needs the data after the loop.

Removing items while iterating by index is easy to get wrong. `retain` keeps the items for which the predicate is true.

## Drill

Read lines from a string (use `include_str!` or a literal). Count words into a `HashMap<String, usize>` with `entry`. Print the map with `{:?}`. Then do the same counts with a `BTreeMap` and notice the key order.

## Sources

- https://doc.rust-lang.org/book/ch08-00-common-collections.html
- https://doc.rust-lang.org/std/collections/index.html
- https://doc.rust-lang.org/std/collections/hash_map/enum.Entry.html
- https://doc.rust-lang.org/std/vec/struct.Vec.html
