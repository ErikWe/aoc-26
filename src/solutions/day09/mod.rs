mod compute;
mod grid;
mod parse;
mod resolve;
mod solver;

pub use solver::solve;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Tile {
    Obstructed,
    Unresolved,
    Vertical,
    Horizontal,
    UpRight,
    UpLeft,
    DownRight,
    DownLeft,
}
