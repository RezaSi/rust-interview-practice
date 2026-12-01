# Learning Materials for Subcommands and Persistence

## Command Trees

Real CLIs group their commands, as in `git remote add` and `docker container ls`. With clap's derive API, the tree is a tree of enums:

```rust
#[derive(Parser)]
struct Cli {
    #[arg(long, global = true, default_value = "config.toml")]
    config: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Manage remotes
    #[command(subcommand)]
    Remote(RemoteCommand),
    /// Show the status
    Status(StatusArgs),
}

#[derive(Subcommand)]
enum RemoteCommand {
    Add { name: String, url: String },
    Remove { name: String },
}

#[derive(Args)]
struct StatusArgs {
    #[arg(short, long)]
    short: bool,
}
```

Matching on the parsed value walks the same tree, and the compiler checks that every command is handled. `#[command(flatten)]` includes the fields of another `Args` struct, which is how commands share groups of options.

## Argument Groups

Some rules are about several arguments together: "at least one of these", "only one of these", "these two together". `ArgGroup` expresses them:

```rust
#[derive(Args)]
#[group(required = true, multiple = true)]   // at least one
struct Changes {
    #[arg(long)] name: Option<String>,
    #[arg(long)] email: Option<String>,
}

#[derive(Args)]
#[group(required = true, multiple = false)]  // exactly one
struct Target {
    #[arg(long)] id: Option<u64>,
    #[arg(long)] name: Option<String>,
}
```

`conflicts_with` and `requires` on single arguments cover the pairwise cases. Because clap checks these while parsing, the error names the arguments involved, and the help shows the rule.

## Separate Parsing From Doing

A command-line program has three parts: turn the arguments into a value, act on it, and report the result. Keeping them apart makes each one testable and keeps error handling in one place:

```rust
pub fn run(args: &[&str], out: &mut impl Write, err: &mut impl Write) -> i32 {
    let cli = match Cli::try_parse_from(args) { /* print clap's error, return 2 */ };
    match execute(cli) {
        Ok(text) => { write!(out, "{text}"); 0 }
        Err(message) => { writeln!(err, "inventory: {message}"); 1 }
    }
}
```

`execute` doesn't print or exit; it returns what happened. That's also what lets a command fail halfway without leaving anything half-done: as long as saving is the last step, an error before it leaves the file as it was.

## Saving Files Safely

`fs::write(path, data)` truncates the file and then writes it. If the program is killed, the disk fills up, or the machine loses power in between, the file is left empty or cut off, and the data is gone. The standard fix is to write a new file and swap it in:

```rust
let temporary = path.with_extension("json.tmp");
fs::write(&temporary, &json)?;
fs::rename(&temporary, path)?;
```

On the same file system, a rename replaces the old file with the new one in a single step: other programs see either the old file or the new one, never a mix. (Surviving a power cut as well needs `File::sync_all` before the rename; crates like tempfile and atomicwrites handle the details.)

Reading needs the same care in the other direction. A missing file is a normal first run, but a file that doesn't parse might be hours of someone's work in a format the program didn't expect. Reporting it and leaving it untouched is the safe choice; replacing it with an empty inventory would destroy it on the next save.

## Money

`0.1 + 0.2 == 0.30000000000000004` in binary floating point, and amounts like $12.50 times 25 accumulate those errors. Money is kept as integers in the smallest unit, cents here, and formatted as dollars only for display. Parsing user input straight into cents, without going through `f64`, means `9.999` can be rejected instead of being rounded silently. For currencies with other minor units, or for arithmetic like tax rates, the rust_decimal crate provides a decimal type.

## Printing Tables

```rust
let width = rows.iter().map(|row| row[0].chars().count()).max().unwrap_or(0);
println!("{:<width$}  {}", row[0], row[1]);
```

`{:<width$}` pads on the right to `width` characters; `{:>width$}` pads on the left, which suits numbers. Width is measured in `char`s, which is right for most text; for text in scripts with wide characters, the unicode-width crate measures the columns a terminal really uses. The comfy-table and tabled crates build tables with borders and wrapping when you need more.

## Coming from Go

This challenge ports the Cobra track's inventory challenge:

- **Command trees.** Cobra builds the tree with `productCmd.AddCommand(addCmd)` at runtime. clap's derive API declares it with types, so a typo in a command name is a compile error rather than a missing command.
- **Shared flags.** Cobra's persistent flags, like `--data`, are inherited by subcommands; clap's `global = true` does the same.
- **Flag groups.** Cobra has `MarkFlagsOneRequired` and `MarkFlagsMutuallyExclusive`; clap's `ArgGroup` covers both, and shows the rules in the help.
- **Saving files.** `os.WriteFile` has the same truncate-then-write problem as `fs::write`, and the fix is the same: write a temporary file and `os.Rename` it.
- **Money.** Go code often uses `float64` for prices, with the same rounding problems; `int64` cents or a decimal package is the fix there too.

## Further Reading

- [Subcommands](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html#subcommands) and [argument relations](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html#argument-relations), in the clap derive tutorial
- [`std::fs::rename`](https://doc.rust-lang.org/std/fs/fn.rename.html)
- [Formatting widths and alignment](https://doc.rust-lang.org/std/fmt/index.html#width), in the standard library's `fmt` documentation
