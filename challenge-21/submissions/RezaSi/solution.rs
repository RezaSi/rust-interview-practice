use std::cmp::Ordering;

/// The index of `target` in the sorted slice `items`, or `None` if it isn't there.
pub fn binary_search<T: Ord>(items: &[T], target: &T) -> Option<usize> {
    // Search the half-open range [low, high): no `mid - 1` that could underflow.
    let (mut low, mut high) = (0, items.len());
    while low < high {
        let mid = low + (high - low) / 2;
        match items[mid].cmp(target) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => low = mid + 1,
            Ordering::Greater => high = mid,
        }
    }
    None
}

/// Same as `binary_search`, written recursively.
pub fn binary_search_recursive<T: Ord>(items: &[T], target: &T) -> Option<usize> {
    if items.is_empty() {
        return None;
    }
    let mid = items.len() / 2;
    match items[mid].cmp(target) {
        Ordering::Equal => Some(mid),
        Ordering::Greater => binary_search_recursive(&items[..mid], target),
        // Indexes in the right half are relative to `mid + 1`.
        Ordering::Less => binary_search_recursive(&items[mid + 1..], target).map(|i| i + mid + 1),
    }
}

/// The first index where `target` could be inserted while keeping `items` sorted.
pub fn find_insert_position<T: Ord>(items: &[T], target: &T) -> usize {
    let (mut low, mut high) = (0, items.len());
    while low < high {
        let mid = low + (high - low) / 2;
        if items[mid] <= *target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    low
}
