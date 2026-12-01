use std::io::Write;

/// Runs `inventory` with `args`, where `args[0]` is the program's name.
/// Writes normal output to `out` and error messages to `err`, and returns the
/// exit code.
pub fn run(args: &[&str], _out: &mut impl Write, _err: &mut impl Write) -> i32 {
    todo!("run inventory with {args:?}")
}
