mod grid;
mod parse;
mod search;
mod solver;

pub use solver::solve;

use crate::{solutions::day10::grid::Grid, util::grid::GridCell};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Tile {
    Path,
    Crystal,
    Shelter,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct GridState {
    grid: Grid,
    robots: Vec<GridCell>,
}
