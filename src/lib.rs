use std::fmt::{self, Display};

mod solutions;
mod solver;
mod util;

pub use solver::solve;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Part {
    One,
    Two,
}

impl Display for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Part::One => write!(f, "part 1"),
            Part::Two => write!(f, "part 2"),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Solution {
    pub part_one: Option<String>,
    pub part_two: Option<String>,
}

impl Solution {
    fn displayed(part_one: Option<impl Display>, part_two: Option<impl Display>) -> Self {
        Self {
            part_one: part_one.map(|p| p.to_string()),
            part_two: part_two.map(|p| p.to_string()),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SolverConfig {
    pub require_part_one: bool,
    pub require_part_two: bool,
}
