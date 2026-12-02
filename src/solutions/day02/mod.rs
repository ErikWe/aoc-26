mod compute;
mod parse;
mod solver;

pub use solver::solve;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct WaypointIndex {
    index: u32,
}
