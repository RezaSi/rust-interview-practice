[View the Scoreboard](SCOREBOARD.md)

# Clap Challenge 3: Subcommands and Persistence

Build **`inventory`**, an inventory management CLI with nested subcommands and a JSON data file that keeps everything between runs. Each run loads the file, does one thing, and saves the file if something changed, so the program has to be careful with it: a missing file is a fresh start, a broken one is an error that leaves the file alone, and a save that's interrupted must not destroy what was there.

## Challenge Requirements

`run(args, out, err)` works like in the previous challenges. The global option `--data <FILE>`, accepted before or after the command, names the data file; it defaults to `inventory.json`. The file's format is up to you.

**Categories**

- `inventory category add <NAME>` prints `Added category <NAME>`. Names are unique ignoring case.
- `inventory category list` prints the names, one per line, sorted ignoring case, or `No categories.`

**Products**

- `inventory product add --name <NAME> --price <PRICE> --category <CATEGORY> [--stock <N>]` prints `Added product <ID>: <NAME>`. Ids start at 1 and are never reused, even after a delete. The category has to exist, matched ignoring case, and the product gets the category's name as it was added. Stock defaults to 0.
- `inventory product list` prints all products as a table, or `No products.`
- `inventory product get <ID>` prints one product as `ID: `, `Name: `, `Price: `, `Category: ` and `Stock: ` lines.
- `inventory product update <ID> [--name] [--price] [--category] [--stock]` changes the given fields and prints `Updated product <ID>`. At least one field is required.
- `inventory product delete <ID>` prints `Deleted product <ID>`.

**Search and stats**

- `inventory search [--name <TEXT>] [--category <NAME>]` lists, as a table, the products whose name contains `TEXT` and whose category is `NAME`, both ignoring case, or prints `No products found.` At least one of the two is required.
- `inventory stats` prints the number of products and categories, the units in stock, and the stock's value, the sum of price times stock.

**Prices** are given in dollars, like `999.99`, `5` or `5.5`, with at most two decimals and no sign, exponent or thousands separator, and are kept as whole cents. They're printed as `$999.99`. Anything else is rejected while parsing, as a usage error.

**Tables** have the columns `ID`, `NAME`, `PRICE`, `CATEGORY` and `STOCK`, each padded to its widest cell, header included, and separated by two spaces, with nothing after the last column. Products appear in id order.

**The data file**

- A missing file is an empty inventory, and only commands that change something create it.
- A file that can't be read or parsed is an error, and the command leaves it untouched.
- A command that fails changes nothing.
- Save by writing a temporary file next to the real one and renaming it over the real one, so the file is always either the old version or the new one.

**Exit codes**: 0 on success, 1 when a command fails, with `inventory: ` and the reason on `err` (an unknown category, a product id that doesn't exist, a duplicate category, a file that can't be read), and 2 for usage errors.

## Types and Function Signatures

```rust
pub fn run(args: &[&str], out: &mut impl Write, err: &mut impl Write) -> i32;
```

## Sample Output

```text
$ inventory category add Electronics
Added category Electronics
$ inventory product add --name Laptop --price 999.99 --category electronics --stock 10
Added product 1: Laptop
$ inventory product list
ID  NAME        PRICE    CATEGORY     STOCK
1   Laptop      $999.99  Electronics  10
2   Coffee Mug  $12.50   Kitchen      25
3   Notebook    $5.00    Stationery   100
$ inventory product get 2
ID: 2
Name: Coffee Mug
Price: $12.50
Category: Kitchen
Stock: 25
$ inventory stats
Products: 3
Categories: 3
Units in stock: 135
Stock value: $10812.40
$ inventory product update 7 --stock 1
inventory: product 7 not found
```

## Testing Requirements

Your solution must pass tests for:

- a missing file behaving as an empty inventory, without being created by reading
- data surviving between runs
- products needing an existing category, matched ignoring case, and categories being unique ignoring case
- parsing prices into cents, and rejecting malformed ones
- the exact table, `get` output and `stats`
- updating only the given fields, needing at least one, and changing nothing when an update fails
- deleting, and ids that aren't reused
- searching by name, category or both, needing at least one, and saying when nothing matched
- reporting a data file that can't be read, and leaving it alone
- `--data` after the subcommand, and help that lists the nested commands

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/clap/challenge-3-subcommands-persistence` from the repository root. It copies the starter code to `crates/clap/challenge-3-subcommands-persistence/submissions/<your-username>/solution.rs`.
- **Implement** `run` and everything behind it.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/clap/challenge-3-subcommands-persistence/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles clap and serde, which takes a little while. Later runs only recompile your code.
