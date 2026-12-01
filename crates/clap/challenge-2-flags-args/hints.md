# Hints for Flags and Arguments

## Hint 1: Global Flags
A flag on the `Parser` struct is only accepted before the subcommand, unless it says `#[arg(short, long, global = true)]`; then clap accepts it anywhere and still puts it in the top-level field.

## Hint 2: Arguments That Repeat and Flags That Are Required
A `Vec<PathBuf>` field is an argument that takes one or more values; add `#[arg(required = true)]` to need at least one. A `bool` flag with `#[arg(short, long, required = true)]` must be given, and clap explains it when it isn't. Use `PathBuf` for paths rather than `String`: paths don't have to be valid UTF-8.

## Hint 3: Checking Values While Parsing
`#[arg(value_parser = clap::value_parser!(u64).range(0..=MAX_CREATE_SIZE))]` rejects sizes outside the range with a clear error. For rules clap doesn't know, write a function `fn(&str) -> Result<char, String>` and pass it as `value_parser = ascii_char`; its error text ends up in clap's message. `value_name = "BYTES"` sets the placeholder shown in the help, and `default_value = "x"` the default, which goes through the value parser like typed input.

## Hint 4: Usage Errors and Failures Are Different
Clap's errors exit with 2, through `error.exit_code()`. Errors your commands find, like a missing file, are failures: print `filecli: ` and the message to `err` and return 1. A small helper that does both keeps the commands short.

## Hint 5: Files
`fs::read_dir` lists a directory; each entry's `file_name()` and `metadata()` give the name, whether it's a directory, and its size. Sort the collected entries by name before printing. `fs::copy` returns the number of bytes copied. For `create`, `OpenOptions::new().write(true).create_new(true)` fails with `ErrorKind::AlreadyExists` if the file exists, which avoids checking first and writing second.

## Hint 6: JSON Output
Collect the entries into a `Vec` of a small struct that derives `Serialize`, with `#[serde(rename = "type")]` on the kind field, since `type` is a keyword, and `#[serde(skip_serializing_if = "Option::is_none")]` on an `Option<u64>` size, so directories have none. `serde_json::to_string` prints it in one line.
