# Hints for Config Layering

## Hint 1: Every Layer Is a Set of Options
Describe each source as a struct of `Option`s: the flags (`Option<u16>` fields in the clap struct, so you can tell "not given" from a value), the file (a struct deriving `Deserialize` with `#[serde(deny_unknown_fields)]`), and the environment. Merging is then the same step four times: if this layer has a value, it replaces the one so far.

## Hint 2: Remember Where Each Value Came From
Keep a value and its source together, as in `struct Setting<T> { value: T, source: Source }`, with an enum `Source { Default, File(PathBuf), Env(&'static str), Flag(&'static str) }` that implements `Display`. A method like `fn layer(&mut self, value: Option<T>, source: Source)` that replaces the setting only when `value` is `Some` keeps the merging short.

## Hint 3: Validate the Result, Not the Layers
Check types while reading each layer, since a port of `"eighty"` can't be used for anything. Check ranges only on the merged configuration, collecting every problem into a `Vec<String>`, each with the setting's source in it.

## Hint 4: Two Flags for One Setting
`--tls` and `--no-tls` are two `bool` flags. `#[arg(long, overrides_with = "no_tls")]` makes them cancel each other, so only the one given last is `true`. Then `--tls` means `Some(true)`, `--no-tls` means `Some(false)`, and neither means `None`.

## Hint 5: Reading TOML
`toml::from_str::<FileLayer>(&text)` deserializes with serde; its error's `Display` includes the line and column and names an unknown key. `toml::to_string(&value)` writes a struct as TOML, keys in field order, which is all `show --format toml` needs.

## Hint 6: Value Enums Outside of clap
The log level comes from clap's flags, from TOML, and from an environment variable. Deriving both `ValueEnum` and serde's `Deserialize` on one enum covers the first two, and `ValueEnum::from_str(text, false)` parses it from the environment.
