use crate::{
    Solution, SolverConfig,
    solutions::day11::{compute, parse},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let instructions = parse::parse_instructions(input).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let part_one = config
        .require_part_one
        .then(|| compute::perform_instructions(2026, &instructions));

    Ok(Solution::displayed(part_one, None::<u32>))
}
