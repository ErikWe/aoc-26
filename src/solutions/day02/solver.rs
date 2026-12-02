use crate::{
    Solution, SolverConfig,
    solutions::day02::{compute, parse},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let waypoint_count = 6;

    let waypoint_indices =
        parse::parse_waypoint_indices(input).map_err(|e| SolverError::Input {
            message: e.to_string(),
        })?;

    let part_one = config
        .require_part_one
        .then(|| compute::compute_distance(&waypoint_indices, waypoint_count));

    let part_two = config
        .require_part_two
        .then(|| compute::compute_maximum_distance(&waypoint_indices, waypoint_count));

    Ok(Solution::displayed(part_one, part_two))
}
