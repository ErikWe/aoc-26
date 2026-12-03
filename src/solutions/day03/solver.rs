use crate::{
    Solution, SolverConfig,
    solutions::day03::{compute, parse},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let grid = parse::parse_grid(input).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let part_one = config
        .require_part_one
        .then_some(compute::count_grid_aligned_squares(&grid));

    let part_two = config
        .require_part_two
        .then_some(compute::count_all_squares(&grid));

    Ok(Solution::displayed(part_one, part_two))
}
