# Hints for String Pattern Matching

## Hint 1: Work With Bytes
`text.as_bytes()` gives you a `&[u8]` you can index in constant time, and byte offsets are exactly what the functions return. You don't need to think about characters at all: in UTF-8, the first byte of a character never looks like a byte from the middle of one, so a byte-for-byte match of a `&str` pattern always starts and ends on character boundaries.

## Hint 2: The Naive Search in One Expression
`windows(m)` yields every `m`-byte window of a slice, and slices compare with `==`:

```rust
text.windows(pattern.len())
    .enumerate()
    .filter(|(_, window)| *window == pattern)
    .map(|(position, _)| position)
    .collect()
```

`windows(0)` panics, so return early for an empty pattern. A pattern longer than the text gives no windows at all, so that case takes care of itself.

## Hint 3: Building the Prefix Table
Walk the pattern from its second byte, keeping `border`: the length of the longest prefix that's also a suffix of what you've seen so far. If the next byte equals `pattern[border]`, the border grows by one. If it doesn't, don't start over from zero. Fall back to the next shorter border, `table[border - 1]`, and try again, until a border can grow or `border` reaches 0:

```rust
while border > 0 && byte != pattern[border] {
    border = table[border - 1];
}
```

For `b"AAACAAAA"` this gives `[0, 1, 2, 0, 1, 2, 3, 3]`. At the last byte the border `"AAA"` can't grow, because the pattern continues with `C`, but the shorter border `"AA"` can.

## Hint 4: KMP Search Is the Same Loop
The search is the same loop run over the text. Keep `matched`, how many bytes of the pattern match the text just before the current position. When `matched` reaches the pattern's length, record `i + 1 - pattern.len()` and continue from `table[matched - 1]`, not from 0, or you'll miss overlapping matches like the ones in `"AAAAAA"`.

## Hint 5: A Rolling Hash
Read a window as a number in base `B`, reduced modulo `M`: `hash = (hash * B + byte) % M` for each byte. To move the window one byte to the right, remove the first byte's share, `first * B^(m - 1)`, then multiply by `B` and add the new byte. Compute `B^(m - 1) % M` once, before the loop. With `B = 256` and `M = 1_000_000_007`, every intermediate value fits in a `u64`.

## Hint 6: Unsigned Arithmetic
A `u64` can't go negative, and in a debug build an overflow or underflow panics ("attempt to subtract with overflow") instead of wrapping. When you remove the first byte, add `M` before subtracting: `(hash + M - first * power % M) % M`.

If you'd rather drop the modulus and let the arithmetic wrap (`wrapping_mul`, `wrapping_add`), use an odd base. With base 256, every multiplication shifts the hash left by 8 bits, so after 8 bytes the oldest bytes fall off the top and the hash depends only on the window's last 8 bytes. In the tests' 10 MB text every window then has the pattern's hash, and the search ends up comparing bytes at every position.

## Hint 7: Equal Hashes Aren't Proof
Different windows can have the same hash. Before you record a match, compare the bytes: `text[start..].starts_with(pattern)`.
