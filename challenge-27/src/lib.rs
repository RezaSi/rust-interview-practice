use std::borrow::Borrow;
use std::collections::{HashSet, VecDeque};
use std::hash::Hash;

/// Two values that can have different types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Pair<T, U> {
    pub first: T,
    pub second: U,
}

impl<T, U> Pair<T, U> {
    pub fn new(_first: T, _second: U) -> Self {
        todo!("build a pair")
    }

    /// The same two values, the other way around.
    pub fn swap(self) -> Pair<U, T> {
        todo!("swap the pair's values")
    }
}

impl<T, U> From<(T, U)> for Pair<T, U> {
    fn from(_tuple: (T, U)) -> Self {
        todo!("build a pair from a tuple")
    }
}

/// A last-in, first-out stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, _value: T) {
        todo!("push onto a stack of {}", self.len())
    }

    /// Removes and returns the most recently pushed value.
    pub fn pop(&mut self) -> Option<T> {
        todo!("pop from a stack of {}", self.len())
    }

    /// The most recently pushed value, without removing it.
    pub fn peek(&self) -> Option<&T> {
        todo!("peek at a stack of {}", self.len())
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// A first-in, first-out queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Queue<T> {
    items: VecDeque<T>,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Self {
            items: VecDeque::new(),
        }
    }

    /// Adds a value at the back.
    pub fn enqueue(&mut self, _value: T) {
        todo!("add to a queue of {}", self.len())
    }

    /// Removes and returns the value at the front.
    pub fn dequeue(&mut self) -> Option<T> {
        todo!("take from a queue of {}", self.len())
    }

    /// The value at the front, without removing it.
    pub fn front(&self) -> Option<&T> {
        todo!("look at the front of a queue of {}", self.len())
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// A collection of distinct values, in no particular order.
#[derive(Debug, Clone)]
pub struct Set<T> {
    items: HashSet<T>,
}

impl<T> Set<T> {
    pub fn new() -> Self {
        Self {
            items: HashSet::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The values, in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter()
    }
}

impl<T: Hash + Eq> Set<T> {
    /// Adds `value`, returning whether it was new.
    pub fn insert(&mut self, _value: T) -> bool {
        todo!("insert into a set of {}", self.len())
    }

    /// Removes `value`, returning whether it was there.
    pub fn remove<Q>(&mut self, _value: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        todo!("remove from a set of {}", self.len())
    }

    pub fn contains<Q>(&self, _value: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        todo!("look up a value in a set of {}", self.len())
    }

    /// The values that are in `self`, `other` or both.
    pub fn union(&self, _other: &Set<T>) -> Set<T>
    where
        T: Clone,
    {
        todo!("unite two sets")
    }

    /// The values that are in both `self` and `other`.
    pub fn intersection(&self, _other: &Set<T>) -> Set<T>
    where
        T: Clone,
    {
        todo!("intersect two sets")
    }

    /// The values that are in `self` but not in `other`.
    pub fn difference(&self, _other: &Set<T>) -> Set<T>
    where
        T: Clone,
    {
        todo!("subtract one set from another")
    }
}

impl<T> Default for Set<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Hash + Eq> FromIterator<T> for Set<T> {
    fn from_iter<I: IntoIterator<Item = T>>(_iter: I) -> Self {
        todo!("collect values into a set")
    }
}

/// The items for which `predicate` returns true, in order.
pub fn filter<T: Clone>(items: &[T], _predicate: impl FnMut(&T) -> bool) -> Vec<T> {
    todo!("filter {} items", items.len())
}

/// The result of calling `f` on each item, in order.
pub fn map<T, U>(items: &[T], _f: impl FnMut(&T) -> U) -> Vec<U> {
    todo!("map {} items", items.len())
}

/// Combines the items into one value: starts with `initial`, then calls `f`
/// with the value so far and each item in turn.
pub fn reduce<T, A>(items: &[T], _initial: A, _f: impl FnMut(A, &T) -> A) -> A {
    todo!("reduce {} items", items.len())
}

pub fn contains<T: PartialEq>(items: &[T], _target: &T) -> bool {
    todo!("search {} items", items.len())
}

/// The index of the first item equal to `target`.
pub fn find_index<T: PartialEq>(items: &[T], _target: &T) -> Option<usize> {
    todo!("find an item among {}", items.len())
}

/// The items without repeats, each where it first appeared.
pub fn remove_duplicates<T: Eq + Hash + Clone>(items: &[T]) -> Vec<T> {
    todo!("remove the duplicates from {} items", items.len())
}
