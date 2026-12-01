# Learning Materials for Config Layering

## Why Layers

A service runs on a laptop, in CI and in production, and each place configures it differently. The common answer is layers, each overriding the ones before it:

1. **Defaults** in the code, so the program runs with no configuration at all.
2. **A config file**, for settings that belong together and change rarely.
3. **Environment variables**, which containers and deployment tools set easily, and which keep secrets out of files in version control.
4. **Command-line flags**, for one-off changes while debugging.

The Twelve-Factor App's chapter on config argues for the environment layer; most tools add the others around it.

## Options Make Layers Easy

The key is telling "not set" apart from "set to the default". If every layer is a struct of `Option`s, merging is mechanical:

```rust
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Layer {
    port: Option<u16>,
    log_level: Option<LogLevel>,
}

impl Layer {
    /// Values from `other` win.
    fn merge(self, other: Layer) -> Layer {
        Layer {
            port: other.port.or(self.port),
            log_level: other.log_level.or(self.log_level),
        }
    }
}
```

With clap, the flags become a `Layer` the same way: fields of type `Option<u16>` are `None` when the flag wasn't given. A field with a `default_value` would always look set, and hide the file and the environment behind it.

## Knowing Where a Value Came From

"Why is the port 9100?" is the first question anyone debugging configuration asks. Keeping the source next to every value answers it, and makes error messages useful:

```rust
struct Setting<T> {
    value: T,
    source: Source,
}

enum Source {
    Default,
    File(PathBuf),
    Env(&'static str),
    Flag(&'static str),
}
```

`workers = 0 (from env SERVERCTL_WORKERS) must be between 1 and 256` tells the reader exactly what to fix. `git config --show-origin` and `systemctl show` do the same for their settings.

## When to Validate

A value with the wrong type, like `port = "9000"` or `SERVERCTL_PORT=eighty`, can't be used at all, so it's an error as soon as its layer is read. Rules about the value itself, like ranges, are better checked on the merged result: a bad value in the file that a flag overrides never takes effect, and rejecting it would only stop someone from fixing the problem with a flag. Collecting every problem and reporting them together saves a round trip per mistake.

## Reading TOML

TOML is the configuration format of the Rust ecosystem, `Cargo.toml` included:

```toml
# comments are allowed
host = "0.0.0.0"
port = 9000

[database]
url = "postgres://localhost/app"
pool_size = 10
```

The toml crate reads it with serde, so the same derives as for JSON apply, and its errors point at the line and column. `#[serde(deny_unknown_fields)]` turns a misspelled key into an error instead of a setting that silently does nothing, which is one of the most common configuration bugs.

## Testing Code That Reads the Environment

`std::env::var` reads the process's environment, which every test running in parallel shares. Setting a variable in one test changes it for all the others, and since Rust 2024, `std::env::set_var` is an `unsafe` function, because changing the environment while another thread reads it is undefined behavior on some platforms. Taking the environment as a parameter avoids all of it:

```rust
pub fn run(args: &[&str], env: &HashMap<String, String>, /* ... */) -> i32

fn main() {
    let env: HashMap<String, String> = std::env::vars().collect();
    // ...
}
```

Each test builds its own map. The same idea applies to the clock, the file system root and anything else a program reads from its surroundings.

clap can read environment variables itself, with `#[arg(long, env = "SERVERCTL_PORT")]` and its `env` feature. That's convenient, but it reads the real process environment, which tests can't safely control, and with the derive API, telling a value from the flag apart from one from the variable means going back to the `ArgMatches` and its `value_source`. So this challenge does the environment layer by hand. Crates like figment and config build whole layered configurations, with sources tracked, when you'd rather not.

## Coming from Go

This challenge ports the idea behind the Cobra track's configuration challenge:

- **Viper** is the usual Go answer: `viper.SetDefault`, `viper.ReadInConfig`, `viper.AutomaticEnv` with `SetEnvPrefix`, and `BindPFlag` to connect Cobra's flags, with the same precedence as here. It's a global key-value store read with `viper.GetInt("port")`; a typo in the key returns zero instead of failing to compile, and a value's source isn't recorded. The Rust version uses typed structs, and figment is the closest crate to Viper, with sources included.
- **Unset versus zero.** Go code often can't tell a flag that wasn't given from one set to its default without asking the flag set (`cmd.Flags().Changed("port")`). In Rust, `Option<u16>` carries that in the type.
- **Environment in tests.** Go's `t.Setenv` sets a variable for one test and refuses to run in parallel tests for the same reason Rust made `set_var` unsafe: the environment is shared by the whole process.

## Further Reading

- [The Twelve-Factor App: Config](https://12factor.net/config)
- [TOML v1.0.0](https://toml.io/en/v1.0.0) and the [toml crate](https://docs.rs/toml/latest/toml/)
- [`std::env::set_var`](https://doc.rust-lang.org/std/env/fn.set_var.html) and why it's unsafe
- The [figment](https://docs.rs/figment/latest/figment/) and [config](https://docs.rs/config/latest/config/) crates
