[View the Scoreboard](SCOREBOARD.md)

# Clap Challenge 2: Flags and Arguments

Build **`filecli`**, a small file manager, to practice the parts of a command line that carry data: global and per-command flags, positional and repeated arguments, required flags, defaults, and values that are checked before your code ever sees them. It works on real files, so it also has to report failures properly: on stderr, with an exit code that scripts can rely on.

## Challenge Requirements

`run(args, out, err)` works like the challenge 1 CLI: `args[0]` is the program's name, output goes to `out`, error messages to `err`, and it returns the exit code.

**`filecli list <DIR> [--format text|json] [-a|--all]`** lists a directory's entries, sorted by name. Entries whose names start with a dot only appear with `--all`.

- `text`, the default, prints one line per entry: a file's name and size in bytes separated by a tab, or a directory's name with a `/` and a tab and `-`.
- `json` prints one JSON array of `{"name": ..., "type": "file", "size": ...}` and `{"name": ..., "type": "dir"}` objects.

**`filecli copy <SOURCE> <DEST> [--overwrite]`** copies a file. If `DEST` exists, it fails without touching it, unless `--overwrite` is given.

**`filecli delete --force <FILES>...`** deletes one or more files. `-f`/`--force` is required, so nothing is deleted by accident. A file that can't be deleted is reported, and the others are still deleted.

**`filecli create <PATH> --size <BYTES> [--fill <CHAR>]`** creates a file of `BYTES` bytes, all equal to `CHAR` (`x` by default). It never replaces an existing file. `--size` is from 0 to `MAX_CREATE_SIZE` (1 MiB), and `--fill` is a single ASCII character; anything else is rejected while parsing, as a usage error.

**`-v`/`--verbose`**, before or after the command, makes the commands that change files say what they did, on `out`:

```text
copied <SOURCE> to <DEST> (<n> bytes)
deleted <FILE>
created <PATH> (<n> bytes)
```

Without `--verbose`, a successful `copy`, `delete` or `create` prints nothing.

**Exit codes and errors.**

- `0` when everything worked.
- `1` when a command failed: a missing source, an existing destination, a file that couldn't be deleted, a directory that couldn't be listed. The message goes to `err`, starts with `filecli: `, and names the path involved; for an existing destination it says that it `already exists`.
- `2` for usage errors found by clap, with clap's message on `err`.

## Types and Function Signatures

```rust
pub const MAX_CREATE_SIZE: u64 = 1024 * 1024;

pub fn run(args: &[&str], out: &mut impl Write, err: &mut impl Write) -> i32;
```

## Sample Output

```text
$ filecli list ./project
b.log	12
docs/	-
notes.txt	5

$ filecli list ./project --format json
[{"name":"b.log","type":"file","size":12},{"name":"docs","type":"dir"},{"name":"notes.txt","type":"file","size":5}]

$ filecli copy notes.txt b.log
filecli: b.log already exists; use --overwrite to replace it
$ echo $?
1

$ filecli delete notes.txt
error: the following required arguments were not provided:
  --force

Usage: filecli delete --force <FILES>...

For more information, try '--help'.
$ echo $?
2
```

## Testing Requirements

Your solution must pass tests for:

- listing a directory as text and as JSON, sorted, with hidden entries only with `--all`, and an invalid format
- listing a directory that doesn't exist
- copying quietly, refusing to replace a file without `--overwrite`, and replacing it with
- copying a missing file, and a missing destination argument
- `delete` without `--force` or without files, deleting several files, and carrying on after one fails
- creating files of a given size and fill, up to `MAX_CREATE_SIZE`; rejecting sizes out of range, sizes that aren't numbers, a missing `--size`, and fills that aren't one ASCII character; never replacing a file
- `create --help` showing `<BYTES>`, `<CHAR>`, `<PATH>` and the default fill
- `--verbose` before and after the command, for `copy`, `create` and `delete`

The tests work in a temporary directory of their own, removed when they finish.

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/clap/challenge-2-flags-args` from the repository root. It copies the starter code to `crates/clap/challenge-2-flags-args/submissions/<your-username>/solution.rs`.
- **Implement** `run` and the types clap needs.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/clap/challenge-2-flags-args/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles clap and serde, which takes a little while. Later runs only recompile your code.
