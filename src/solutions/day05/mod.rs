mod compute;
mod parse;
mod solver;

pub use solver::solve;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Button {
    Append { value: u32 },
    Multiply { value: u32 },
    Divide { value: u32 },
    Replace { key: u32, value: u32 },
    Octal,
    Remove,
}
