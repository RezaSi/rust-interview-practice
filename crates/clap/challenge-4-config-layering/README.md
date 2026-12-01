[View the Scoreboard](SCOREBOARD.md)

# Clap Challenge 4: Config Layering

Build **`serverctl`**, which works out a server's configuration from four sources: built-in defaults, a TOML file, `SERVERCTL_*` environment variables, and command-line flags, each overriding the ones before it. That's how most services are configured, and the hard parts are the edges: which source won, what to do with a value that's wrong in one layer but fixed in a later one, and error messages that say where a bad value came from.

## Challenge Requirements

`run(args, env, out, err)` works like the previous challenges, with one more parameter: `env` holds the environment variables. Read variables from it, never from the process's real environment, so that tests can give every run its own.

**Settings, defaults and sources**

| Setting | Type | Default | File key | Environment | Flag |
|---------|------|---------|----------|-------------|------|
| host | string | `127.0.0.1` | `host` | `SERVERCTL_HOST` | `--host` |
| port | 1 to 65535 | `8080` | `port` | `SERVERCTL_PORT` | `--port` |
| workers | 1 to 256 | `4` | `workers` | `SERVERCTL_WORKERS` | `--workers` |
| log_level | `error`, `warn`, `info`, `debug` or `trace` | `info` | `log_level` | `SERVERCTL_LOG_LEVEL` | `--log-level` |
| tls | boolean | `false` | `tls` | `SERVERCTL_TLS` | `--tls` / `--no-tls` |

- **The file** is TOML, named by `--config <FILE>` or, without the flag, by `SERVERCTL_CONFIG`. Without either, there's no file. A file that's named but can't be read, isn't valid TOML, has a key that isn't in the table, or has a value of the wrong type is an error; the message names the file, and for type errors, the line.
- **Environment variables** that are empty count as unset. `SERVERCTL_TLS` accepts `true`, `false`, `yes`, `no`, `1` and `0`, ignoring case. A value that can't be parsed is an error naming the variable and the value.
- **Flags** can come before or after the command. `--tls` and `--no-tls` override each other, so the last one given wins. A flag value of the wrong type, like `--port eighty`, is a usage error.
- **Ranges** are checked once all layers are merged, so a later layer can fix an earlier one: `workers = 0` in the file with `--workers 4` is fine. A value out of range is an error that names the setting, the value and its source, like `workers = 0 (from file /etc/app.toml) must be between 1 and 256`. An empty or blank host is an error too. Every range problem is reported, one per line, not only the first.

**Commands**

- `serverctl show` prints each setting as `<key> = <value> (<source>)`, in the order of the table, where the source is `default`, `file <path>`, `env <VARIABLE>` or `flag <--flag>`.
- `serverctl show --format toml` prints the effective values as a TOML file that `--config` would accept.
- `serverctl check` prints `configuration is valid`.

**Exit codes**: 0 on success; 1 when the configuration has a problem, with each problem on its own line on `err`, starting with `serverctl: `; 2 for usage errors.

## Types and Function Signatures

```rust
pub fn run(
    args: &[&str],
    env: &HashMap<String, String>,
    out: &mut impl Write,
    err: &mut impl Write,
) -> i32;
```

A real `main` passes the process's environment: `std::env::vars().collect()`.

## Sample Output

With `/etc/app.toml` containing `port = 9000` and `workers = 8`:

```text
$ SERVERCTL_PORT=9100 SERVERCTL_LOG_LEVEL=warn serverctl show --config /etc/app.toml --host 0.0.0.0
host = 0.0.0.0 (flag --host)
port = 9100 (env SERVERCTL_PORT)
workers = 8 (file /etc/app.toml)
log_level = warn (env SERVERCTL_LOG_LEVEL)
tls = false (default)

$ serverctl show --config /etc/app.toml --format toml
host = "127.0.0.1"
port = 9000
workers = 8
log_level = "info"
tls = false

$ serverctl check --workers 0 --port 0
serverctl: port = 0 (from flag --port) must be between 1 and 65535
serverctl: workers = 0 (from flag --workers) must be between 1 and 256
```

## Testing Requirements

Your solution must pass tests for:

- the defaults, and each layer overriding the ones before it, with the source of every value
- flags before and after the command
- the config file named by `--config` or `SERVERCTL_CONFIG`, with the flag winning
- `--tls` and `--no-tls`, where the last one wins, and every accepted `SERVERCTL_TLS` value
- empty environment variables counting as unset
- `show --format toml` producing a file that reads back as the same configuration
- a missing file, unknown keys, and wrong types in the file with their line
- bad environment values naming the variable, and bad flag values as usage errors
- ranges checked on the merged result, naming the source, with every problem reported
- `--help` listing the options and commands

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/clap/challenge-4-config-layering` from the repository root. It copies the starter code to `crates/clap/challenge-4-config-layering/submissions/<your-username>/solution.rs`.
- **Implement** `run` and the layering behind it.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/clap/challenge-4-config-layering/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles clap, serde and toml, which takes a little while. Later runs only recompile your code.
