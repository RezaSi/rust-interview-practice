# Hints for Palindrome Checker

## Hint 1: Clean Up, Then Compare
The straightforward approach: keep only the letters and digits, lowercase them, and compare the result with its reverse. `s.chars().filter(...)` keeps the characters you want.

## Hint 2: Lowercase Beyond ASCII
`char::to_ascii_lowercase` leaves `É` alone. `char::to_lowercase` handles every alphabet, but returns an iterator (a few characters lowercase to more than one), so use it with `flat_map`.

## Hint 3: Comparing Without Building Two Strings
You don't have to collect anything. The filtered, lowercased iterator can be read from both ends: `next()` takes from the front, `next_back()` from the back. Compare pairs until the ends meet.

```rust
while let (Some(front), Some(back)) = (chars.next(), chars.next_back()) {
    // compare front and back
}
```

## Hint 4: Reversing a Number
`n % 10` is the last digit and `n / 10` drops it. Build the reversed number by repeatedly multiplying it by 10 and adding the next digit, then compare it with the original.

## Hint 5: The Overflow
Reversed, `18446744073709551615` (`u64::MAX`) is `51615590737044764481`, which doesn't fit in a `u64`. In a debug build that's a panic. Build the reversed number in a `u128` (`u128::from(digit)`), or only reverse half of the digits and compare the halves.
