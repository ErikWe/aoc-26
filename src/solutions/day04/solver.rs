use crate::{Solution, SolverConfig, solutions::day04::compute, solver::SolverError};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let part_one = config
        .require_part_one
        .then(|| compute::sum_shortest_instruction_lengths(input.trim().lines()));

    let part_two = config.require_part_two.then(|| {
        compute::compute_shortest_instruction_length(&itertools::join(input.trim().lines(), ""))
    });

    Ok(Solution::displayed(part_one, part_two))
}
