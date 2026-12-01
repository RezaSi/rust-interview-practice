[View the Scoreboard](SCOREBOARD.md)

# Clap Challenge 1: Basic CLI

Build **`taskcli`**, a small task manager CLI, with clap's derive API. You describe the command line as a struct and an enum, and clap parses the arguments, writes the help text, handles `--version`, and explains mistakes. The CLI is a function, `run`, that takes the arguments and two writers, so the tests can check its output and exit code without starting a process.

## Challenge Requirements

`run(args, out, err)` behaves like the `taskcli` program would: `args[0]` is the program's name, normal output goes to `out`, error messages to `err`, and the return value is the exit code.

| Command | Output | Exit code |
|---------|--------|-----------|
| `taskcli` | the help, the same as `taskcli --help` | 0 |
| `taskcli --help`, `-h` or `help` | the help | 0 |
| `taskcli help <command>` or `taskcli <command> --help` | that command's help | 0 |
| `taskcli --version` or `-V` | `taskcli 1.0.0` | 0 |
| `taskcli version` | `taskcli version 1.0.0` | 0 |
| `taskcli about` | the about text below | 0 |
| `taskcli add <TITLE> [--priority low\|medium\|high]` | `Added task: <TITLE> (priority: <priority>)` | 0 |

`--priority` has the short form `-p` and defaults to `medium`.

The help's first line is `Task Manager CLI - Manage your tasks efficiently`, and the commands are described as:

- `version`: Show version information
- `about`: About this application
- `add`: Add a task

The `about` command prints exactly:

```text
Task Manager CLI v1.0.0
A simple and efficient task management tool built with Rust and clap.
Perfect for managing your daily tasks from the command line.

License: MIT
```

**Usage errors**, such as an unknown command, an unexpected argument, a missing title or a priority that isn't one of the three, print clap's error message to `err` and exit with code 2. Clap's messages already say what was wrong; don't replace them.

## Types and Function Signatures

```rust
pub const VERSION: &str = "1.0.0";

pub fn run(args: &[&str], out: &mut impl Write, err: &mut impl Write) -> i32;
```

A `main` that uses it is two lines:

```rust
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    std::process::exit(run(&args, &mut std::io::stdout(), &mut std::io::stderr()));
}
```

## Sample Output

```text
$ taskcli
Task Manager CLI - Manage your tasks efficiently

Usage: taskcli [COMMAND]

Commands:
  version  Show version information
  about    About this application
  add      Add a task
  help     Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version

$ taskcli add "Buy milk" -p high
Added task: Buy milk (priority: high)

$ taskcli add "Buy milk" --priority urgent
error: invalid value 'urgent' for '--priority <PRIORITY>'
  [possible values: low, medium, high]

For more information, try '--help'.
```

## Testing Requirements

Your solution must pass tests for:

- the help, with no command, with `--help`, `-h` and `help`, on `out` with exit code 0
- the help of a single command
- `version`, `--version` and `-V`
- the exact `about` text
- adding tasks, with and without `--priority`, `-p` before the title, and `--` before a title that starts with a dash
- usage errors on `err` with exit code 2: a bad priority, listing the possible values, a missing title, unknown commands and unexpected arguments

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/clap/challenge-1-basic-cli` from the repository root. It copies the starter code to `crates/clap/challenge-1-basic-cli/submissions/<your-username>/solution.rs`.
- **Implement** `run` and the types clap needs.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/clap/challenge-1-basic-cli/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles clap, which takes a little while. Later runs only recompile your code.
