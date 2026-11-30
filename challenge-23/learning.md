# Learning Materials for String Pattern Matching

## Strings Are Bytes

A Rust `&str` is a slice of bytes that's guaranteed to be valid UTF-8. ASCII characters take one byte, `é` takes two, `日` three and `🦀` four. Indexing and slicing a `&str` use byte offsets, which is why `str::find` returns one, and why this challenge does too:

```rust
let text = "café café";
assert_eq!(text.find("fé"), Some(2));
assert_eq!(&text[8..], "fé"); // the second "fé" starts at byte 8
assert_eq!(text.len(), 11); // 11 bytes...
assert_eq!(text.chars().count(), 9); // ...but 9 characters
```

Slicing in the middle of a character panics: `&text[4..]` here, because `é` takes bytes 3 and 4.

You can search a `&str` byte by byte without decoding characters. UTF-8 is self-synchronizing: the first byte of a character (`0xxxxxxx` or `11xxxxxx`) never equals a continuation byte (`10xxxxxx`), so a valid pattern can only match where a character starts, and the match ends where a character ends. The standard library's searches work on bytes for the same reason.

## The Naive Search

Try every position: O(n × m) time in the worst case and no extra space. It's fine for short patterns and small inputs, and because slice comparison compiles to an optimized `memcmp`, it's quicker in practice than the big-O suggests. The worst case is a text like `aaaa…` with a pattern like `aaa…ab`: almost the whole pattern matches at every position before the last byte fails.

## Knuth-Morris-Pratt

Say you're searching for `ABABCABAB` and you've matched `ABAB` when the next byte of text turns out not to be `C`. The naive search starts over one position later and reads bytes it has already seen. KMP notices that the last two bytes matched, `AB`, are also the first two bytes of the pattern, so it carries on as if it had just matched `AB`, without moving back in the text.

The prefix table (also called the failure function, or the LPS array, for "longest proper prefix which is also a suffix") records that for every prefix of the pattern:

```
pattern:  A  B  A  B  C  A  B  A  B
table:    0  0  1  2  0  1  2  3  4
```

`table[3] = 2` says: after matching `ABAB`, the last two bytes are also the first two. The search is a short loop over the text:

```rust
for (i, &byte) in text.iter().enumerate() {
    while matched > 0 && byte != pattern[matched] {
        matched = table[matched - 1]; // fall back to a shorter border
    }
    if byte == pattern[matched] {
        matched += 1;
    }
    if matched == pattern.len() {
        matches.push(i + 1 - pattern.len());
        matched = table[matched - 1]; // keep overlapping matches
    }
}
```

Building the table is the same loop with the pattern matched against itself.

The `while` inside the `for` looks like it could make this quadratic, but it can't: `matched` grows by at most one per byte of text, and every fallback shrinks it, so there are at most n fallbacks in total. That amortized argument is a common follow-up question in interviews.

## Rabin-Karp

Rabin-Karp reads each window of text as a number in base `B`, reduced modulo `M`:

```
hash("abc") = ('a' × B² + 'b' × B + 'c') mod M
```

Sliding the window one byte to the right takes three operations instead of rehashing `m` bytes: subtract the old first byte times `B^(m - 1)`, multiply by `B`, add the new byte. Equal windows always have equal hashes, so when the hashes differ, the window can't match. When they're equal it may be a collision, so compare the bytes.

That makes the average time O(n + m) and the worst case O(n × m), when many windows share the pattern's hash: by bad luck, because of a weak hash, or because someone who knows your `B` and `M` built the input. A prime `M` around 10⁹ makes accidental collisions rare.

Rabin-Karp is at its best when you search for many patterns of the same length at once: put their hashes in a `HashSet` and check each window's hash against it. Plagiarism checkers and "longest repeated substring" solutions use this idea.

## Overflow in Rust

Integer overflow panics in debug builds and wraps silently in release builds. Hashing code should say which behavior it wants:

```rust
let a = x.wrapping_mul(B); // wraps on purpose
let b = x.checked_mul(B); // None if it would overflow
let c = x * B % M; // fine while x < M and M * B fits in a u64
let d = (x + M - y) % M; // subtraction that can't go below zero, for x, y < M
```

Wrapping arithmetic (modulo 2⁶⁴) is fast and works on ordinary text if the base is odd, though inputs can be crafted to collide, so prefer a prime modulus for untrusted input. With an even base like 256, every multiplication shifts bits out of the top, and after 8 bytes the hash has forgotten everything but the window's last 8 bytes.

## Comparing the Algorithms

| Algorithm | Time | Extra space | Good for |
|-----------|------|-------------|----------|
| Naive | O(n × m) worst case | O(1) | short patterns, small inputs |
| KMP | O(n + m) always | O(m) for the table | guaranteed linear time, text that arrives as a stream |
| Rabin-Karp | O(n + m) average, O(n × m) worst case | O(1) | many patterns of the same length |

The space column leaves out the result: returning every match takes up to O(n).

## What the Standard Library Uses

`str::find` and `str::match_indices` use the Two-Way algorithm (Crochemore and Perrin, 1991): linear time like KMP, constant extra space, and fast in practice. Two differences from this challenge:

- `match_indices` returns non-overlapping matches: `"AAAAAA".match_indices("AA")` finds positions 0, 2 and 4.
- An empty pattern matches at every character boundary: `"abc".match_indices("")` finds 0, 1, 2 and 3. This challenge returns nothing for an empty pattern, like the Go version. Both are defensible; in an interview, say which one you picked.

Outside the standard library, the `memchr` crate's `memmem` module has a very fast substring search, `aho-corasick` finds many patterns in one pass over the text, and the `regex` crate uses both.

## Coming from Go

If you solved this challenge in the Go track:

- **Same byte model:** Go strings are UTF-8 bytes too, `text[i]` is a byte in both languages, and `strings.Index` also returns byte offsets. Code that indexes bytes ports directly. Code that converts to `[]rune` in Go, or `Vec<char>` in Rust, reports character positions instead.
- **Negative remainders:** Go's `int` can go negative, so Go code fixes the hash with `if hash < 0 { hash += prime }`. A `u64` can't; add `M` before you subtract.
- **Overflow:** Go integers wrap silently. Rust panics in debug builds, which catches accidental overflow in hash code early.
- **Empty results:** Go returns `nil` or `[]int{}`. `Vec::new()` doesn't allocate, so returning an empty `Vec` costs nothing.
- **Go uses Rabin-Karp too:** for long patterns, `strings.Index` switches to Rabin-Karp when a simpler scan keeps hitting false starts. Its hash uses wrapping `uint32` arithmetic with the odd base 16777619.

## Further Reading

- [The Rust Book: Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html)
- [`slice::windows`](https://doc.rust-lang.org/std/primitive.slice.html#method.windows) and [`str::match_indices`](https://doc.rust-lang.org/std/primitive.str.html#method.match_indices)
- [Knuth–Morris–Pratt algorithm on Wikipedia](https://en.wikipedia.org/wiki/Knuth%E2%80%93Morris%E2%80%93Pratt_algorithm)
- [Rabin–Karp algorithm on Wikipedia](https://en.wikipedia.org/wiki/Rabin%E2%80%93Karp_algorithm)
- [Two-way string-matching algorithm on Wikipedia](https://en.wikipedia.org/wiki/Two-way_string-matching_algorithm)
- [`memchr::memmem`](https://docs.rs/memchr/latest/memchr/memmem/index.html)
