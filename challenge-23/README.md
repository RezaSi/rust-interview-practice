[View the Scoreboard](SCOREBOARD.md)

# Challenge 23: String Pattern Matching

## Problem Statement

Find every place a pattern occurs in a text. It's what an editor's search box, `grep` and DNA sequence tools do all day, and the three classic algorithms for it make a good interview topic, because each one fixes a weakness of the one before.

1. `naive_pattern_match`: try every starting position and compare the pattern byte by byte. Simple, but O(n × m): with a text of `a`s and a pattern that differs only near its end, it compares almost the whole pattern at every position.
2. `kmp_search`: the Knuth-Morris-Pratt algorithm. It never steps back in the text. When a byte doesn't match, a table computed from the pattern alone (`prefix_table`) says how much of what already matched can be kept. O(n + m).
3. `rabin_karp_search`: the Rabin-Karp algorithm. It keeps a hash of the current window of text, updates it in constant time as the window slides along, and compares bytes only where the hash equals the pattern's. O(n + m) on average.

## Function Signatures

```rust
pub fn naive_pattern_match(text: &str, pattern: &str) -> Vec<usize>
pub fn prefix_table(pattern: &[u8]) -> Vec<usize>
pub fn kmp_search(text: &str, pattern: &str) -> Vec<usize>
pub fn rabin_karp_search(text: &str, pattern: &str) -> Vec<usize>
```

## Input Format

- `text`: the string to search.
- `pattern`: the string to look for.

## Output Format

- The three search functions return the position of every occurrence of `pattern` in `text`, in increasing order. Occurrences can overlap: `"AA"` occurs at 0, 1, 2, 3 and 4 in `"AAAAAA"`.
- Positions are byte offsets, the kind of index `str::find` returns, so `&text[position..]` starts with the pattern. In ASCII text that's the same as counting characters. In `"café café"`, `"fé"` is at 2 and 8, not 2 and 7, because `é` takes two bytes.
- An empty pattern, or one longer than the text, matches nowhere: return an empty `Vec`.
- `prefix_table(pattern)` has one entry per byte. Entry `i` is the length of the longest proper prefix of `pattern[..=i]` that is also a suffix of it ("proper" meaning shorter than `pattern[..=i]` itself). For `b"ABABCABAB"` that's `[0, 0, 1, 2, 0, 1, 2, 3, 4]`. The last entry is 4 because `"ABAB"` both starts and ends `"ABABCABAB"`.

## Requirements

1. Write the searches yourself. Don't use `str::find`, `str::match_indices` or other search functions from the standard library or crates.
2. `kmp_search` gets its table from `prefix_table` and never moves backwards in the text.
3. `rabin_karp_search` updates its hash in constant time when the window moves, and compares the actual bytes whenever the hashes match: two different windows can have the same hash.
4. `kmp_search` and `rabin_karp_search` run in linear time. The tests give each of them 5 seconds for 10 MB of text on which a naive search would make trillions of comparisons. Tests run in debug builds, and a linear solution still needs well under a second.

## Sample Input and Output

### Sample Input 1

```
naive_pattern_match("ABABDABACDABABCABAB", "ABABCABAB")
```

### Sample Output 1

```
[10]
```

### Sample Input 2

```
kmp_search("AABAACAADAABAABA", "AABA")
```

### Sample Output 2

```
[0, 9, 12]
```

### Sample Input 3

```
rabin_karp_search("GEEKSFORGEEKS", "GEEK")
```

### Sample Output 3

```
[0, 8]
```

### Sample Input 4

```
naive_pattern_match("AAAAAA", "AA")
```

### Sample Output 4

```
[0, 1, 2, 3, 4]
```

### Sample Input 5

```
kmp_search("café café", "fé")
```

### Sample Output 5

```
[2, 8]
```

### Sample Input 6

```
prefix_table(b"AAACAAAA")
```

### Sample Output 6

```
[0, 1, 2, 0, 1, 2, 3, 3]
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 23` from the repository root. It copies the starter code to `challenge-23/submissions/<your-username>/solution.rs`.
- **Implement** the four functions. `naive_pattern_match` and `prefix_table` are good places to start.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-23/submissions/<your-username>
cargo test
```

Or from the `challenge-23/` directory:

```bash
./run_tests.sh <your-username>
```
