use std::fmt::{self, Display};

use crate::{
    Part, Solution, SolverConfig,
    solutions::{day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SolverError {
    NoSolver,
    Internal { message: String },
    Input { message: String },
    NoSolution { message: String, part: Option<Part> },
    NoSolutionFound { message: String, part: Option<Part> },
}

impl Display for SolverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SolverError::NoSolver => write!(f, "no solver registered for day"),
            SolverError::Internal { message } => write!(f, "internal error: {message}"),
            SolverError::Input { message } => write!(f, "invalid input: {message}"),
            SolverError::NoSolution { message, part } => match part {
                Some(part) => write!(f, "no solution for {part}: {message}"),
                None => write!(f, "no solution: {}", message),
            },
            SolverError::NoSolutionFound { message, part } => match part {
                Some(part) => write!(f, "no solution found for {part}: {message}",),
                None => write!(f, "no solution found: {}", message),
            },
        }
    }
}

impl std::error::Error for SolverError {}

pub fn solve(day: u8, input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    match day {
        1 => day01::solve(input, config),
        2 => day02::solve(input, config),
        3 => day03::solve(input, config),
        4 => day04::solve(input, config),
        5 => day05::solve(input, config),
        6 => day06::solve(input, config),
        7 => day07::solve(input, config),
        8 => day08::solve(input, config),
        9 => day09::solve(input, config),
        10 => day10::solve(input, config),
        11 => day11::solve(input, config),
        _ => Err(SolverError::NoSolver),
    }
}
