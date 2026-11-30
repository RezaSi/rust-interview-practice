# Learning Materials for Slice Operations

## `Vec<T>`, Arrays and Slices

Rust has three related types for sequences:

| Type | Size | Owns its data | Example |
|------|------|---------------|---------|
| `[T; N]` (array) | fixed, known at compile time | yes | `[1, 2, 3]` |
| `Vec<T>` | grows and shrinks | yes, on the heap | `vec![1, 2, 3]` |
| `&[T]` / `&mut [T]` (slice) | known at runtime | no, borrows from an array or `Vec` | `&v[1..3]` |

A slice is a view: a pointer and a length. Functions that only need to *read* a sequence should take `&[T]`, because then they work with arrays, vectors and parts of either:

```rust
fn sum(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

let v = vec![1, 2, 3, 4];
let a = [5, 6, 7];
sum(&v);       // a &Vec<i32> becomes a &[i32] automatically
sum(&a);
sum(&v[1..3]); // just [2, 3]
```

Taking `&Vec<i32>` instead would rule out arrays and sub-slices for no benefit. Clippy warns about it (`ptr_arg`).

## Mutable Slices

`&mut [T]` lets a function change elements but not the length: it can swap, overwrite and sort, but not push or remove. That's enough for many in-place algorithms:

```rust
fn double_all(numbers: &mut [i32]) {
    for n in numbers.iter_mut() {
        *n *= 2;
    }
}
```

Because the borrow is mutable, nothing else can read or write the data while the function runs; the compiler checks that at the call site. To change the length, a function needs `&mut Vec<T>`.

## Borrowing Rules in Practice

You can hand out many `&[T]` at once, or exactly one `&mut [T]`, but not both:

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];
// reverse_in_place(&mut v); // error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
println!("{first}");
```

It seems strict until you remember what reversing does to `first`: the reference would now point at a different element. Rust rules that out before the program runs.

## Iterator Methods for Slices

| Task | Expression |
|------|------------|
| maximum | `numbers.iter().max()` (returns `Option<&i32>`) |
| reversed copy | `numbers.iter().rev().copied().collect::<Vec<_>>()` |
| keep some | `numbers.iter().copied().filter(\|n\| ...).collect::<Vec<_>>()` |
| reverse in place | `numbers.reverse()` |
| sort | `numbers.sort_unstable()` |
| remove adjacent repeats | `vec.dedup()` |

`copied()` turns an iterator of `&i32` into one of `i32`. It's available for `Copy` types and costs nothing.

## Coming from Go

If you solved this challenge in the Go track:

- **One type vs three:** Go's `[]int` is both the growable vector and the view, and several slices can share one backing array. `append` on a sub-slice can then overwrite elements another slice still sees. Rust separates owning (`Vec<T>`) from borrowing (`&[T]`) and the borrow checker rules out that kind of sharing bug.
- **Empty results:** Go's `FindMax` returns `0` for an empty slice, which can't be told apart from a real maximum of `0`. `Option<i32>` keeps the two cases apart.
- **In place:** Go's idiom `for i, j := 0, len(s)-1; i < j; i, j = i+1, j-1 { s[i], s[j] = s[j], s[i] }` becomes `slice.swap(i, j)`, or simply `slice.reverse()`. Go 1.21 added `slices.Reverse` and `slices.Max`.
- **Remainders:** `%` truncates towards zero in both languages, so `-3 % 2` is `-1` in Go too. For a result that's never negative, Rust has `rem_euclid`.

## Further Reading

- [The Rust Book: The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
- [The Rust Book: References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [Slice methods in the standard library](https://doc.rust-lang.org/std/primitive.slice.html)
- [Rust by Example: Arrays and Slices](https://doc.rust-lang.org/rust-by-example/primitives/array.html)
