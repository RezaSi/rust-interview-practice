# Learning Materials for Basic CLI

## Describing a Command Line

clap's derive API turns types into a parser:

```rust
use clap::{Parser, Subcommand};

/// A tiny notes app
#[derive(Parser)]
#[command(name = "notes", version)]
struct Cli {
    /// Print more detail
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Add a note
    Add { text: String },
    /// List the notes
    List,
}

let cli = Cli::parse();
match cli.command {
    Command::Add { text } => { /* ... */ }
    Command::List => { /* ... */ }
}
```

The types do most of the work. A `bool` field is a flag, an `Option<T>` an optional value, a `Vec<T>` a value that can repeat, a plain `T` a required one. A field with `#[arg(short, long)]` is an option, `-v` or `--verbose`, and one without is positional. Doc comments become help text. `version` without a value takes the version from `Cargo.toml`.

Values are parsed with `FromStr`, so numbers, paths and your own types work. A wrong value is reported with what was expected, before your code runs.

## Help, Version and Errors

clap writes the `--help` text, a help for every subcommand, `--version`, and error messages that point at the mistake and suggest fixes, like `tip: a similar subcommand exists: 'add'`. It also follows the usual conventions for exit codes: 0 for help and version, 2 for usage errors.

`Cli::parse()` handles all of that by printing and exiting the process. `Cli::try_parse_from(args)` returns a `Result` instead, which is what a testable `run` function needs. Help and version arrive as an `Err` too, because parsing stopped before producing a `Cli`; `error.use_stderr()` and `error.exit_code()` say how to treat each one.

## Value Enums

```rust
#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
}

#[arg(long, value_enum, default_value_t = Format::Text)]
format: Format,
```

The possible values come from the variant names, in kebab-case, and appear in the help and in errors. Matching on the enum afterwards is exhaustive, so adding a format makes the compiler point at every place that has to handle it.

## A CLI as a Function

`main` is hard to test: it reads the real arguments, writes to the real terminal and exits the process. Moving everything into a function that takes its inputs and outputs as parameters fixes that:

```rust
pub fn run(args: &[&str], out: &mut impl Write, err: &mut impl Write) -> i32 { /* ... */ }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    std::process::exit(run(&args, &mut std::io::stdout().lock(), &mut std::io::stderr()));
}
```

Tests call `run` with a `Vec<u8>` for each writer and check the bytes and the code. The trycmd and assert_cmd crates test the real binary instead, which is worth adding for the parts that `run` doesn't cover, like how the program behaves when stdout is a closed pipe.

## Conventions Worth Following

- Output goes to stdout, so it can be piped; errors and diagnostics go to stderr.
- Exit 0 on success, nonzero on failure, 2 for wrong usage.
- `--help` and `--version` exit 0, because the user got what they asked for.
- `--` ends the options: everything after it is an argument, even if it starts with a dash.

The Command Line Interface Guidelines, at clig.dev, go into much more detail.

## Coming from Go

This challenge ports the Cobra track's first challenge:

- **Commands.** Cobra builds commands at runtime: `&cobra.Command{Use: "version", Short: "...", Run: func(...) {...}}`, added to the root with `AddCommand`. clap's derive API describes the same tree with types, and the result of parsing is a value you `match` on, rather than callbacks that Cobra calls.
- **Flags.** Cobra flags are bound to variables, `cmd.Flags().StringVarP(&priority, "priority", "p", "medium", "...")`, and validated by hand. In clap, the field's type decides the parsing and validation, and a `ValueEnum` rejects anything outside its variants with a helpful message.
- **Testing.** Cobra commands are tested by calling `SetArgs` and `SetOut` on the root command and running `Execute`. Taking the arguments and writers as parameters of `run` is the same idea.
- **Completions.** Cobra generates shell completion scripts with a built-in `completion` command; for clap, the clap_complete crate does it.

## Further Reading

- [The clap derive tutorial](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html) and [derive reference](https://docs.rs/clap/latest/clap/_derive/index.html)
- [Command Line Interface Guidelines](https://clig.dev/)
- [Command Line Applications in Rust](https://rust-cli.github.io/book/), a short book
