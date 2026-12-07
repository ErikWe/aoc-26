use crate::{
    Solution, SolverConfig,
    solutions::day01::compute::{self, ComputeError},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let products = compute::compute_products(input.trim().lines()).map_err(|e| match &e {
        ComputeError::LessThanThreeUnique => SolverError::NoSolution {
            message: e.to_string(),
            part: None,
        },
        ComputeError::ParseId { .. } => SolverError::Input {
            message: e.to_string(),
        },
    })?;

    let part_one = config.require_part_one.then_some(products.most_common);
    let part_two = config.require_part_two.then_some(products.least_common);

    Ok(Solution::displayed(part_one, part_two))
}
