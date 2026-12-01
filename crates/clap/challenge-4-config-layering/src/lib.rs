use std::collections::HashMap;
use std::io::Write;

/// Runs `serverctl` with `args`, where `args[0]` is the program's name, and
/// with `env` as its environment variables. Writes normal output to `out` and
/// error messages to `err`, and returns the exit code.
pub fn run(
    args: &[&str],
    env: &HashMap<String, String>,
    _out: &mut impl Write,
    _err: &mut impl Write,
) -> i32 {
    todo!("run serverctl with {args:?} and {} variables", env.len())
}
