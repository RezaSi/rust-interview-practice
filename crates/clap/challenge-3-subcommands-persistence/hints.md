# Hints for Subcommands and Persistence

## Hint 1: Nesting Subcommands
A variant of the top-level `Subcommand` enum can hold another one: `#[command(subcommand)] Product(ProductCommand)` makes `inventory product <...>` with the commands of `ProductCommand`. Variants can also hold a struct that derives `Args`, which is tidier when a command has many arguments.

## Hint 2: At Least One of These
Put the optional fields in a struct that derives `Args`, mark the struct `#[group(required = true, multiple = true)]`, and include it with `#[command(flatten)]`. clap then insists on at least one of them, and explains which, while still allowing several.

## Hint 3: Split Parsing From Doing
Have one function run a parsed command against the loaded inventory and return either the text to print or an error message, plus whether anything changed. `run` then has three jobs: parse, call it, and print the result or the error with the right exit code. Save only when the command succeeded and changed something.

## Hint 4: Loading and Saving
`fs::read_to_string` returning an error of kind `ErrorKind::NotFound` means a fresh inventory; any other error, or JSON that doesn't parse, is a failure. To save, write the JSON to the data file's path with `.tmp` added, then `fs::rename` it over the data file: a rename within a directory replaces the file in one step.

## Hint 5: Prices
Split the text at the `.` with `split_once`, check that both parts are only digits, with one or two after the point, and combine them as `dollars * 100 + cents`, remembering that `5.5` means 50 cents, not 5. `checked_mul` and `checked_add` turn a huge number into an error instead of a panic. Use the function as `value_parser = parse_price`.

## Hint 6: Aligned Columns
Build all rows as strings first, the header included, then find each column's widest cell, and print each cell with `format!("{cell:<width$}")`, followed by two spaces, except for the last column, which is printed as it is.
