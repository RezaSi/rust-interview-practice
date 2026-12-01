use std::io::Write;

/// taskcli's version.
pub const VERSION: &str = "1.0.0";

/// Runs `taskcli` with `args`, where `args[0]` is the program's name, the way
/// `std::env::args` gives them. Writes normal output to `out` and error
/// messages to `err`, and returns the exit code.
pub fn run(args: &[&str], _out: &mut impl Write, _err: &mut impl Write) -> i32 {
    todo!("run taskcli with {args:?}")
}
