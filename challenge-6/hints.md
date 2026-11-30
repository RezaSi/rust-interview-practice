# Hints for Word Frequency Counter

## Hint 1: Splitting on a Condition
`str::split` doesn't only take a character or a string. It also accepts a closure, and splits wherever the closure returns `true`: `text.split(|c: char| !c.is_alphanumeric())`. You'll get empty pieces between consecutive separators; filter those out.

## Hint 2: Letters Beyond ASCII
`char::is_alphanumeric` follows Unicode, so `ü` and `Ç` are letters. `is_ascii_alphanumeric` would treat them as separators.

## Hint 3: Apostrophes
Don't split on apostrophes. Keep them in the piece, then remove them while you build the word. Build the word with an iterator over the piece's characters: filter out the apostrophes, lowercase the rest, `collect::<String>()`.

## Hint 4: Lowercasing a `char`
`c.to_lowercase()` returns an iterator, not a `char`, because a few characters lowercase to more than one. `flat_map(char::to_lowercase)` handles that for you.

## Hint 5: Counting with the Entry API
The usual pattern for counting with a `HashMap`:

```rust
*counts.entry(word).or_insert(0) += 1;
```

`entry` looks the key up once, `or_insert` adds it if it's missing, and you get a mutable reference to the count either way.

## Hint 6: Sorting by Two Keys
For `most_frequent`, turn the map into a `Vec<(String, usize)>`, sort it, and keep the first `n`. `sort_by` takes a comparison closure, and `Ordering::then_with` chains a second comparison for ties:

```rust
ranked.sort_by(|(word_a, count_a), (word_b, count_b)| {
    count_b.cmp(count_a).then_with(|| word_a.cmp(word_b))
});
ranked.truncate(n);
```

Note `count_b.cmp(count_a)`: comparing in reverse gives the highest count first.
