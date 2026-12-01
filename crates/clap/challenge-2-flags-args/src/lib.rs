use std::io::Write;

/// The largest file `filecli create` makes: 1 MiB.
pub const MAX_CREATE_SIZE: u64 = 1024 * 1024;

/// Runs `filecli` with `args`, where `args[0]` is the program's name. Writes
/// normal output to `out` and error messages to `err`, and returns the exit
/// code.
pub fn run(args: &[&str], _out: &mut impl Write, _err: &mut impl Write) -> i32 {
    todo!("run filecli with {args:?}")
}
