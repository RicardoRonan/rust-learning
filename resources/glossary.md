# Glossary

Short definitions for the notes. The lesson next to each term is where it is taught.

**Owner.** The binding responsible for a value. When the owner goes out of scope, the value is dropped. Lesson 04.

**Move.** Transfer of ownership. The source binding is no longer valid. Lesson 04.

**Copy.** A type that is duplicated on assignment. The source stays valid. Marker trait. Lesson 04.

**Clone.** An explicit duplicate, written `.clone()`. May allocate. Lesson 04.

**Drop.** The destructor. Runs when the owner is done, unless the value was moved. Lesson 04.

**Borrow.** A reference, `&T` or `&mut T`, that uses a value the reference does not own. Lesson 05.

**Shared reference.** `&T`. Any number may exist. The value stays put. Lesson 05.

**Exclusive reference.** `&mut T`. One at a time. The path you mutate through. Lesson 05.

**Slice.** A view of a contiguous sequence: `&[T]` or `&str`. Pointer plus length. Lesson 05.

**Lifetime.** The region of the program where a borrow is valid. Written `'a` when the compiler needs you to connect an output borrow to an input borrow. Lesson 11.

**`'static`.** A lifetime that lasts for the rest of the program. As a bound `T: 'static`, a type you may hold until the process ends. Owned data meets that bound. Lesson 11.

**Fat pointer.** A pointer plus extra word. `&str` and `&[T]` carry a length. `&dyn Trait` carries a vtable. Lesson 17.

**DST.** Dynamically sized type: `str`, `[T]`, `dyn Trait`. Lives behind a pointer. Lesson 17.

**Trait.** A named set of behavior other types can implement. Lesson 10.

**Generic.** A function or type parameterized by a type, a lifetime, or a const value. Monomorphized: the compiler generates a copy per concrete use. Lesson 10.

**Trait object.** `dyn Trait`. Dynamic dispatch through a vtable. The trait must be object-safe. Lesson 10.

**Object-safe.** A trait can be `dyn Trait` when its methods do not need to know the concrete size. No generic methods, and `Self` is not returned by value. Lesson 10.

**Orphan rule.** You may implement a trait for a type when your crate owns the trait or the type. Lesson 10.

**Newtype.** A one-field struct that makes a distinct type. Also the way around the orphan rule. Lesson 17.

**Monomorphization.** Compile-time copy of generic code for each concrete type. Lesson 10.

**Lifetime elision.** The three rules by which the compiler inserts lifetimes you left out. Lesson 11.

**Interior mutability.** Mutation through a shared reference, checked at runtime (`Cell`, `RefCell`) or by a lock (`Mutex`). Lesson 14.

**Smart pointer.** A type that owns something and implements `Deref`, often `Drop`. `Box`, `Rc`, `Arc`. Lesson 14.

**Send.** Safe to move this value to another thread. Lesson 15.

**Sync.** Safe to share `&T` across threads. Equivalent idea: `&T` is `Send`. Lesson 15.

**Future.** A state machine that does work when polled. `async fn` returns one. Lesson 16.

**Pin.** A pointer contract: the pointee will not be moved. Needed for self-referential futures. Lesson 16.

**Runtime.** The executor that polls futures. Tokio is the one to learn. Lesson 16.

**Unsafe.** The block or function where you take over a proof the compiler cannot do. Lesson 19.

**Undefined behavior.** A broken language rule (dangling pointer, data race, invalid value). Safe code has undefined behavior only if some unsafe block was wrong. Lesson 19.

**Soundness.** Safe code cannot cause undefined behavior, because every unsafe block in the dependency tree keeps its contract. Lesson 19.

**Hygiene.** A macro's local names stay local to the macro. Lesson 18.

**Crate.** The compilation unit: a library or a binary. Lesson 08.

**Package.** A `Cargo.toml` plus its crates. Lesson 08.

**Edition.** Opt-in language dialect (`2015`, `2018`, `2021`, `2024`). Crates of different editions link together. Lesson 01.

**Feature.** A Cargo switch that turns optional code and optional dependencies on. Lesson 20.

**RAII.** A value whose `Drop` releases a resource: file, lock, socket. Lesson 14 and lesson 21.

**Poison.** A `Mutex` whose holder panicked. The next `lock` returns `Err`. Lesson 15.

**Coherence.** The rule that a trait impl is unique, so the compiler knows which one to use. The orphan rule is part of it. Lesson 10.
