use crate::{Solution, SolverConfig, solutions::day04::compute, solver::SolverError};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let part_one = config
        .require_part_one
        .then_some(compute::compute_minimum_instructions(input));

    let part_two = config
        .require_part_two
        .then(|| compute::compute_minimum_instructions(&itertools::join(input.lines(), "")));

    Ok(Solution::displayed(part_one, part_two))
}
