use crate::{
    Solution, SolverConfig,
    solutions::day01::{compute, parse},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let ids = parse::parse_ids(input).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let products = compute::compute_products(&ids).ok_or_else(|| SolverError::NoSolution {
        message: String::from("require at least three unique IDs"),
        part: None,
    })?;

    let part_one = config.require_part_one.then_some(products.most_common);
    let part_two = config.require_part_two.then_some(products.least_common);

    Ok(Solution::displayed(part_one, part_two))
}
