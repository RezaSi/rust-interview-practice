# Hints for Basic CLI

## Hint 1: A Struct and an Enum
Derive `Parser` on a struct for the program and `Subcommand` on an enum for its commands, and connect them with a field marked `#[command(subcommand)]`. `#[command(name = "taskcli", version = VERSION)]` on the struct sets the name and turns on `--version`. Doc comments become help text: the struct's is the program's description, each variant's describes its command.

## Hint 2: No Command at All
Make the subcommand field an `Option<Command>`. When it's `None`, print the program's help yourself: `Cli::command()`, from the `CommandFactory` trait, builds clap's description of the CLI, and `render_help()` turns it into the same text `--help` prints.

## Hint 3: Parse Without Exiting
`Cli::parse()` prints errors and exits the process, which would end the test run. `Cli::try_parse_from(args)` returns a `Result` instead.

## Hint 4: Help and Version Are Errors Too
When the user asks for `--help` or `--version`, `try_parse_from` returns an `Err` whose text is the help or the version. `error.use_stderr()` says whether it belongs on stderr, false for help and version, and `error.exit_code()` gives the code, 0 or 2. Writing `error` with `write!` prints its message.

## Hint 5: Arguments and Flags
A field of a subcommand variant without attributes is a positional argument: `title: String` is the required `<TITLE>`. `#[arg(short, long)]` makes a flag `-p`/`--priority`. An enum that derives `ValueEnum` limits the values to its variants, lowercased, and clap lists them when a value is wrong; `default_value_t = Priority::Medium` sets the default.
