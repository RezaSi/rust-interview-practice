# Learning Materials for Generic Data Structures

## Generics and Trait Bounds

A generic type or function has type parameters, and its trait bounds say what those types must be able to do:

```rust
pub fn find_index<T: PartialEq>(items: &[T], target: &T) -> Option<usize> {
    items.iter().position(|item| item == target)
}
```

Inside `find_index`, the only thing the compiler knows about `T` is that it implements `PartialEq`, so `==` works and nothing else does. Leave the bound out and `item == target` is a compile error. This is the main difference from duck typing, and from C++ templates, which are only checked when instantiated: a generic Rust function is checked once, against its bounds, and every caller that satisfies them is guaranteed to compile.

Each bound in this challenge has a reason:

| Bound | Needed for |
|-------|------------|
| none | `Stack<T>`, `Queue<T>`, `map`, `reduce`: they move values around but never look at them |
| `PartialEq` | `contains` and `find_index` compare with `==` |
| `Hash + Eq` | a `HashSet` needs to hash values and compare the ones that land in the same bucket |
| `Clone` | `filter`, `union` and friends return owned values built from borrowed ones |

`filter` deserves a second look. It gets `&[T]` and returns `Vec<T>`, so it has to produce new `T` values from references, which only `Clone` can do. Go copies values silently; Rust makes the copy visible in the signature. If you'd rather not clone, take the vector by value and use `Vec::retain`.

## Bounds Go on Impls, Not on Types

`Set<T>` itself has no bounds:

```rust
pub struct Set<T> {
    items: HashSet<T>,
}

impl<T> Set<T> {
    pub fn new() -> Self { /* works for any T */ }
}

impl<T: Hash + Eq> Set<T> {
    pub fn insert(&mut self, value: T) -> bool { /* needs hashing */ }
}

impl<T: Hash + Eq> Set<T> {
    pub fn union(&self, other: &Set<T>) -> Set<T>
    where
        T: Clone, // only union and friends need Clone
    { /* ... */ }
}
```

Putting each bound on the smallest piece of code that needs it keeps the type usable in as many places as possible. The standard library does the same: `HashSet::new` has no bounds at all.

The same thinking explains why the starter code writes `Default` by hand instead of `#[derive(Default)]`. The derive adds a `T: Default` bound, so a derived `Stack<Ticket>::default()` would only work if `Ticket` had a default value, which a stack doesn't need.

## `Option` Instead of Errors

Go's `Pop() (T, error)` returns a zero value and `ErrEmptyCollection` for an empty stack. Rust's `pop` returns `Option<T>`, the same as `Vec::pop`: there's no zero value to make up, and the caller has to deal with `None` before using the value.

`peek` returns `Option<&T>`, a reference into the stack rather than a copy. The borrow checker then makes sure the stack doesn't change while that reference is alive:

```rust
let top = stack.peek();
stack.push(4); // error[E0502]: cannot borrow `stack` as mutable because it is also borrowed as immutable
println!("{top:?}");
```

## Looking Up a `String` With a `&str`

```rust
pub fn contains<Q>(&self, value: &Q) -> bool
where
    T: Borrow<Q>,
    Q: Hash + Eq + ?Sized,
```

`T: Borrow<Q>` says "a `T` can be viewed as a `Q`, and hashes and compares the same way". `String` implements `Borrow<str>`, so a `Set<String>` can be searched with a `&str` without building a `String` just for the lookup. `?Sized` allows `Q` to be a type without a fixed size, like `str`. `HashMap::get` and `HashSet::contains` use exactly this signature. Go methods can't have type parameters of their own, so this kind of signature isn't possible there.

## Closures: `Fn`, `FnMut` and `FnOnce`

Every closure implements one or more of three traits, depending on what it does with the variables it captures:

- `FnOnce`: can be called once. Every closure implements it.
- `FnMut`: can be called many times and may change what it captured, like `calls += 1`.
- `Fn`: can be called many times, even at the same time from several places, and only reads what it captured.

A function that takes a closure should ask for the least it needs. `filter`, `map` and `reduce` call the closure several times, one call after another, so `FnMut` is right: it accepts every closure that `Fn` would, plus the ones that keep state. `std::iter::Iterator::map` takes `FnMut` for the same reason.

`impl FnMut(&T) -> bool` in argument position is shorthand for a generic parameter:

```rust
pub fn filter<T: Clone, P: FnMut(&T) -> bool>(items: &[T], predicate: P) -> Vec<T>
```

Either way, the function is compiled separately for each closure type, and the call can be inlined.

## Implementing Standard Traits

Implementing a standard trait plugs your type into the rest of the language:

- `From<(T, U)> for Pair<T, U>` also gives you `Into`, so `(a, b).into()` works anywhere a `Pair` is expected.
- `FromIterator<T> for Set<T>` makes `.collect()` build a `Set`.
- `Default` lets `Stack::default()`, `..Default::default()` and `#[derive(Default)]` on structs containing a `Stack` work.

Natural next steps for these types would be `IntoIterator` (so `for x in &set` works), `Extend` (to add many values at once) and `PartialEq` for `Set`.

## The Standard Library Already Has These

Every helper in this challenge exists as an iterator method: `filter`, `map`, `fold` (what this challenge calls `reduce`; `Iterator::reduce` uses the first item as the starting value), `any` and `position`. `Vec::dedup` removes repeats that are next to each other, which after sorting means all of them, but it doesn't keep the original order. Writing them once by hand is the best way to understand what the real ones do.

## How Generics Are Compiled

Rust compiles a separate copy of a generic function for each set of types it's used with. This is called monomorphization. `find_index::<i32>` and `find_index::<String>` become two ordinary functions, as fast as handwritten ones, at the cost of a larger binary and longer compile times. When you'd rather have one copy, trait objects (`&dyn Trait`, `Box<dyn Trait>`) do dynamic dispatch instead. Go takes a middle path: it compiles one copy per "GC shape" (roughly, per memory layout) and passes a dictionary of type information at runtime.

## Coming from Go

If you solved this challenge in the Go track:

- **Constraints:** Go's `any` is a Rust type parameter with no bounds; `comparable` corresponds to `Eq + Hash` for map keys and sets, or `PartialEq` when you only need `==`; `cmp.Ordered` corresponds to `Ord` or `PartialOrd`.
- **Errors for empty collections:** `(T, error)` with a zero value becomes `Option<T>`.
- **Copies:** Go copies values on assignment and return without saying so. In Rust, values move by default, and copying a value that isn't `Copy` takes an explicit `Clone`, which shows up as a bound.
- **Methods with type parameters:** Go doesn't allow them, so its `Union(s1, s2)` is a function. Rust allows them, so `contains<Q>` and `a.union(&b)` are methods.
- **Constructors:** Go's `NewStack[int]()` returns a pointer. Rust's `Stack::new()` returns the value itself, and the caller decides where it lives.

## Further Reading

- [The Rust Book: Generic Types, Traits, and Lifetimes](https://doc.rust-lang.org/book/ch10-00-generics.html)
- [The Rust Book: Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [`std::borrow::Borrow`](https://doc.rust-lang.org/std/borrow/trait.Borrow.html) and [`std::iter::FromIterator`](https://doc.rust-lang.org/std/iter/trait.FromIterator.html)
- [Rust API Guidelines: Interoperability](https://rust-lang.github.io/api-guidelines/interoperability.html), on which standard traits to implement
