mod compute;
mod parse;
mod solver;

pub use solver::solve;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Parameters<'a> {
    seed: &'a str,
    start: u64,
    length: u64,
}
