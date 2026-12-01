# Learning Materials for Flags and Arguments

## Arguments, Options and Flags

```rust
#[derive(Parser)]
struct Cli {
    /// Positional: required, in order
    input: PathBuf,

    /// Positional and repeated: one or more
    #[arg(required = true)]
    extra: Vec<PathBuf>,

    /// An option that takes a value, with a default
    #[arg(short, long, default_value_t = 4)]
    jobs: usize,

    /// An optional option
    #[arg(long)]
    output: Option<PathBuf>,

    /// A flag: present or not
    #[arg(short, long)]
    quiet: bool,

    /// A flag counted: -vvv is 3
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,
}
```

The field's type tells clap a lot: `Option<T>` makes a value optional, `Vec<T>` lets it repeat, `bool` makes a flag. `PathBuf` is the right type for paths, because file names don't have to be UTF-8, and a `String` would reject ones that aren't.

`global = true` on a top-level argument lets it appear after a subcommand too: `tool -v build` and `tool build -v` mean the same thing.

## Checking Values While Parsing

Values are checked before your code runs, so it only ever sees good ones:

```rust
#[arg(long, value_parser = clap::value_parser!(u16).range(1..))]
port: u16,

#[arg(long, value_parser = parse_duration)]
timeout: Duration,

fn parse_duration(text: &str) -> Result<Duration, String> {
    let seconds: u64 = text.strip_suffix('s').ok_or("use a number of seconds, like 30s")?
        .parse().map_err(|_| format!("{text} isn't a number of seconds"))?;
    Ok(Duration::from_secs(seconds))
}
```

A rejected value produces clap's usual error, naming the argument and including your message, and exits with code 2. `value_name` changes the placeholder in the help (`--size <BYTES>`), and defaults go through the same parser as typed values.

## Exit Codes

Scripts and CI pipelines read exit codes, so they're part of a CLI's interface:

- `0`: success.
- `1`: the command ran and failed: a file was missing, a network call failed.
- `2`: the command line itself was wrong. clap uses 2 for usage errors, following the tradition of Unix tools.

Some tools go further, with codes from BSD's `sysexits.h`, like 66 for a missing input; whatever the scheme, document it and keep it stable.

## Failing Well

- **Errors on stderr.** Output on stdout can be piped into another program; error messages mixed into it would corrupt the data.
- **Say what failed and where.** `filecli: cannot copy a.txt to b.txt: No such file or directory` beats `error: io error`. Start with the program's name, so the message makes sense in a log.
- **Keep going when it makes sense.** `rm a b c` deletes `b` and `c` even if `a` is missing, and reports `a` at the end with a nonzero exit code. Stopping at the first failure is right when later steps depend on earlier ones.
- **Don't check, then act.** Checking that a file doesn't exist and then creating it leaves a window where another process can create it first. `create_new(true)` makes the check part of the operation.
- **Quiet on success.** Unix tools traditionally print nothing when everything worked; `--verbose` is there for people who want details.

## Coming from Go

This challenge ports the Cobra track's flags challenge:

- **Persistent flags** in Cobra, `rootCmd.PersistentFlags()`, are flags every subcommand accepts. In clap, `global = true` does that.
- **Required flags** use `cmd.MarkFlagRequired("force")` in Cobra; in clap, `required = true` in the attribute, and the help shows it.
- **Argument counts** use validators like `cobra.ExactArgs(2)` or `cobra.MinimumNArgs(1)`; in clap, the types say it: two `PathBuf` fields are exactly two arguments, a required `Vec` is at least one.
- **Value checks** in Cobra usually happen at the top of `RunE`. In clap they're part of the argument's definition, so the help, the error message and the check stay together.
- **Paths.** Go strings can hold any bytes, so Go code rarely thinks about non-UTF-8 file names. Rust's `String` can't hold them, which is why paths are `PathBuf` and `OsString`.

## Further Reading

- [Arg attributes](https://docs.rs/clap/latest/clap/_derive/index.html#arg-attributes), in the clap derive reference
- [`value_parser!`](https://docs.rs/clap/latest/clap/macro.value_parser.html) and [`ArgAction`](https://docs.rs/clap/latest/clap/enum.ArgAction.html)
- [Errors](https://rust-cli.github.io/book/in-depth/exit-code.html) and exit codes, in Command Line Applications in Rust
- [Command Line Interface Guidelines](https://clig.dev/)
