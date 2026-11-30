[View the Scoreboard](SCOREBOARD.md)

# Challenge 6: Word Frequency Counter

## Problem Statement

Write a function `count_word_frequency` that takes a piece of text and returns a map from each word to the number of times it appears. The comparison is case-insensitive, so "Hello" and "hello" count as the same word.

Then write `most_frequent`, which answers the question an interviewer asks next: what are the top `n` words?

## Function Signature

```rust
pub fn count_word_frequency(text: &str) -> HashMap<String, usize>
pub fn most_frequent(text: &str, n: usize) -> Vec<(String, usize)>
```

## Input Format

- A string `text` with words separated by spaces, punctuation or line breaks.
- For `most_frequent`, the number of words `n` to return.

## Output Format

- `count_word_frequency`: a map from lowercase words to their counts.
- `most_frequent`: up to `n` `(word, count)` pairs, highest count first. Words with the same count are ordered alphabetically.

## Constraints

- A word is a sequence of letters and digits. Any Unicode letter counts, not just `a` to `z`.
- Words are lowercased before counting.
- An apostrophe inside a word is dropped, so `Let's` counts as `lets`. Both the straight `'` and the typographic `’` apostrophe count.
- Every other character that isn't a letter or digit separates words: spaces, punctuation, hyphens (`new-lines` is two words), line breaks.
- `0 <= text.len() <= 10_000`

## Sample Input and Output

### Sample Input 1

```
count_word_frequency("The quick brown fox jumps over the lazy dog.")
```

### Sample Output 1

```
{"the": 2, "quick": 1, "brown": 1, "fox": 1, "jumps": 1, "over": 1, "lazy": 1, "dog": 1}
```

### Sample Input 2

```
count_word_frequency("Hello, hello! Let's go.")
```

### Sample Output 2

```
{"hello": 2, "lets": 1, "go": 1}
```

### Sample Input 3

```
most_frequent("pear apple fig apple pear fig kiwi", 3)
```

### Sample Output 3

```
[("apple", 2), ("fig", 2), ("pear", 2)]
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 6` from the repository root. It copies the starter code to `challenge-6/submissions/<your-username>/solution.rs`.
- **Implement** `count_word_frequency` and `most_frequent`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-6/submissions/<your-username>
cargo test
```

Or from the `challenge-6/` directory:

```bash
./run_tests.sh <your-username>
```
