/// The index of `target` in the sorted slice `items`, or `None` if it isn't there.
pub fn binary_search<T: Ord>(items: &[T], _target: &T) -> Option<usize> {
    todo!("search {} sorted items with a loop", items.len())
}

/// Same as `binary_search`, written recursively.
pub fn binary_search_recursive<T: Ord>(items: &[T], _target: &T) -> Option<usize> {
    todo!("search {} sorted items recursively", items.len())
}

/// The first index where `target` could be inserted while keeping `items` sorted.
pub fn find_insert_position<T: Ord>(items: &[T], _target: &T) -> usize {
    todo!("find where to insert into {} sorted items", items.len())
}
