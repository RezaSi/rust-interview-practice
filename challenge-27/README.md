[View the Scoreboard](SCOREBOARD.md)

# Challenge 27: Generic Data Structures

## Problem Statement

Write a few small data structures and helpers that work for any type: a pair, a stack, a queue, a set, and the classic slice functions `filter`, `map` and `reduce`.

Rust's generics look a lot like Go's at first (`Stack<T>` against `Stack[T any]`), but where Go has `any` and `comparable`, Rust has traits, and every capability a generic function uses has to appear in its bounds: hashing and equality (`Hash + Eq`), comparing (`PartialEq`), duplicating values (`Clone`). Reading the bounds in the starter code, and working out why each one is there, is half of this challenge.

## Types and Function Signatures

The starter code defines the types and the methods that only pass through to the field inside (`new`, `len`, `is_empty` and `Set::iter`). You implement these:

```rust
// Two values, possibly of different types.
impl<T, U> Pair<T, U> {
    pub fn new(first: T, second: U) -> Self
    pub fn swap(self) -> Pair<U, T>
}
impl<T, U> From<(T, U)> for Pair<T, U>

// Last in, first out.
impl<T> Stack<T> {
    pub fn push(&mut self, value: T)
    pub fn pop(&mut self) -> Option<T>
    pub fn peek(&self) -> Option<&T>
}

// First in, first out.
impl<T> Queue<T> {
    pub fn enqueue(&mut self, value: T)
    pub fn dequeue(&mut self) -> Option<T>
    pub fn front(&self) -> Option<&T>
}

// Distinct values, in no particular order.
impl<T: Hash + Eq> Set<T> {
    pub fn insert(&mut self, value: T) -> bool
    pub fn remove<Q>(&mut self, value: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized
    pub fn contains<Q>(&self, value: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized
    pub fn union(&self, other: &Set<T>) -> Set<T> where T: Clone
    pub fn intersection(&self, other: &Set<T>) -> Set<T> where T: Clone
    pub fn difference(&self, other: &Set<T>) -> Set<T> where T: Clone
}
impl<T: Hash + Eq> FromIterator<T> for Set<T>

pub fn filter<T: Clone>(items: &[T], predicate: impl FnMut(&T) -> bool) -> Vec<T>
pub fn map<T, U>(items: &[T], f: impl FnMut(&T) -> U) -> Vec<U>
pub fn reduce<T, A>(items: &[T], initial: A, f: impl FnMut(A, &T) -> A) -> A
pub fn contains<T: PartialEq>(items: &[T], target: &T) -> bool
pub fn find_index<T: PartialEq>(items: &[T], target: &T) -> Option<usize>
pub fn remove_duplicates<T: Eq + Hash + Clone>(items: &[T]) -> Vec<T>
```

## Behavior

- **`Pair`:** `swap` returns the two values the other way around. `Pair::from((a, b))`, or `(a, b).into()`, builds a pair from a tuple.
- **`Stack` and `Queue`:** `pop`, `peek`, `dequeue` and `front` return `None` when there's nothing to return. `peek` and `front` give a reference to the value without removing it.
- **`Set`:** `insert` returns `true` if the value is new, and `remove` returns `true` if the value was there. `contains` and `remove` accept any borrowed form of the value, so you can search a `Set<String>` with a `&str`. `union`, `intersection` and `difference` return new sets and leave both inputs as they were. Implementing `FromIterator` is what lets `.collect()` build a `Set`.
- **`filter`, `map` and `reduce`** keep the items in order and call the closure once per item. The closure may change variables it has captured, which is why the bound is `FnMut`. `reduce` starts from `initial` and passes the value so far into each call.
- **`find_index`** returns the index of the first matching item, or `None`.
- **`remove_duplicates`** keeps the first occurrence of each value, in the original order, in O(n) time. The tests give it 400,000 items.

## Sample Input and Output

### Sample Input 1

```
Pair::new("answer", 42).swap()
```

### Sample Output 1

```
Pair { first: 42, second: "answer" }
```

### Sample Input 2

```
let mut stack = Stack::new();
for n in [1, 2, 3] {
    stack.push(n);
}
stack.peek()
stack.pop()
stack.len()
```

### Sample Output 2

```
Some(3)
Some(3)
2
```

### Sample Input 3

```
let mut queue = Queue::new();
for word in ["first", "second", "third"] {
    queue.enqueue(word);
}
queue.dequeue()
queue.front()
```

### Sample Output 3

```
Some("first")
Some("second")
```

### Sample Input 4

```
let a: Set<i32> = [1, 2, 3].into_iter().collect();
let b: Set<i32> = [3, 4, 5].into_iter().collect();
a.intersection(&b).contains(&3)
a.difference(&b).len()
```

### Sample Output 4

```
true
2
```

### Sample Input 5

```
filter(&[1, 2, 3, 4, 5, 6], |n| n % 2 == 0)
map(&[1, 2, 3], |n| n * n)
reduce(&[1, 2, 3, 4, 5], 0, |sum, n| sum + n)
remove_duplicates(&[1, 2, 2, 3, 1])
```

### Sample Output 5

```
[2, 4, 6]
[1, 4, 9]
15
[1, 2, 3]
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 27` from the repository root. It copies the starter code to `challenge-27/submissions/<your-username>/solution.rs`.
- **Implement** the methods and functions that contain `todo!()`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-27/submissions/<your-username>
cargo test
```

Or from the `challenge-27/` directory:

```bash
./run_tests.sh <your-username>
```
