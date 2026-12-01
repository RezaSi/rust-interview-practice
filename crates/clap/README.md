# Clap Challenges

clap is the command-line parser most Rust tools are built on, cargo included. You describe the command line with structs and enums, and clap parses it, writes the help, and explains mistakes. These four challenges port the Cobra track of the Go repository: a first CLI, flags and arguments, nested subcommands with a data file, and configuration from several sources.

Every challenge is written as a function, `run(args, out, err) -> exit code`, so the tests can check output and exit codes without starting a process. A real `main` is two lines around it.

## Challenge Overview

### [Challenge 1: Basic CLI](./challenge-1-basic-cli/)
**Difficulty:** Beginner | **Time:** 30-45 min

Build `taskcli`: subcommands, help, version, a positional argument and a flag with fixed values, and usage errors on the right stream with the right exit code.

**Topics:** `Parser`, `Subcommand`, `ValueEnum`, `try_parse_from`, help and version, exit codes

### [Challenge 2: Flags and Arguments](./challenge-2-flags-args/)
**Difficulty:** Intermediate | **Time:** 45-60 min

Build `filecli`, a small file manager: global and per-command flags, repeated arguments, a required flag, values checked while parsing, and failures reported properly.

**Topics:** `global`, `required`, `value_parser`, ranges, custom parsers, exit code 1 versus 2

### [Challenge 3: Subcommands and Persistence](./challenge-3-subcommands-persistence/)
**Difficulty:** Intermediate | **Time:** 60-90 min

Build `inventory`: nested subcommands, argument groups, money parsed into cents, aligned tables, and a JSON data file that's saved so that a crash can't corrupt it.

**Topics:** nested `Subcommand`s, `ArgGroup`, `flatten`, atomic saves, separating parsing from doing

### [Challenge 4: Config Layering](./challenge-4-config-layering/)
**Difficulty:** Advanced | **Time:** 75-90 min

Build `serverctl`: merge defaults, a TOML file, environment variables and flags, show where every value came from, and validate the result with errors that name the source of a bad value.

**Topics:** layered configuration, tracking sources, TOML with serde, testable environment access

## Learning Path

```
Challenge 1: Basic CLI
        ↓
Challenge 2: Flags and Arguments
        ↓
Challenge 3: Subcommands and Persistence
        ↓
Challenge 4: Config Layering
```

The challenges are best done in order. Challenges 2 to 4 use serde; the [serde track](../serde/) covers it if it's new to you.

## Working on a Challenge

```bash
./create_submission.sh crates/clap/challenge-1-basic-cli
cd crates/clap/challenge-1-basic-cli/submissions/<your-username>
cargo test
```

When the tests pass, open a pull request that adds only your `solution.rs`, the same as for the classic challenges.

## Patterns You'll Use Throughout

### Parse Without Exiting

```rust
let cli = match Cli::try_parse_from(args) {
    Ok(cli) => cli,
    Err(error) => {
        let stream: &mut dyn Write = if error.use_stderr() { err } else { out };
        let _ = write!(stream, "{error}");
        return error.exit_code(); // 0 for --help and --version, 2 for usage errors
    }
};
```

### Output on stdout, Errors on stderr

Normal output goes to `out`, so it can be piped into other programs. Errors go to `err`, start with the program's name, and say what failed and on which file or value.

### Exit Codes Scripts Can Rely On

0 when everything worked, 1 when a command failed, 2 when the command line itself was wrong.

## Coming from Go

Cobra builds the command tree at runtime from `cobra.Command` values and binds flags to variables; clap's derive API declares the tree with types, so parsing produces a value you `match` on, and a misspelled flag or a missing case is a compile error. Cobra's persistent flags are clap's `global` arguments, its flag groups are clap's `ArgGroup`s, and Viper's layered configuration is what challenge 4 builds by hand. Every challenge's `learning.md` has a "Coming from Go" section on the parts it covers.

## Resources

- [The clap derive tutorial](https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html) and [clap's documentation](https://docs.rs/clap)
- [Command Line Applications in Rust](https://rust-cli.github.io/book/)
- [Command Line Interface Guidelines](https://clig.dev/)
