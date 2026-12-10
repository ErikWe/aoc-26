use crate::{
    Part, Solution, SolverConfig,
    solutions::day10::{parse, search},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let grid_states = parse::parse_grids(input).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let part_one = config
        .require_part_one
        .then(|| {
            grid_states
                .iter()
                .map(|grid_state| {
                    search::find_fewest_instructions_individual(
                        &grid_state.grid,
                        &grid_state.robots,
                    )
                })
                .product::<Option<usize>>()
                .ok_or(SolverError::NoSolution {
                    message: String::from("failed to find paths"),
                    part: Some(Part::One),
                })
        })
        .transpose()?;

    let part_two = config
        .require_part_one
        .then(|| {
            grid_states
                .iter()
                .map(|grid_state| {
                    search::find_fewest_instructions_synced(&grid_state.grid, &grid_state.robots)
                })
                .product::<Option<usize>>()
                .ok_or(SolverError::NoSolution {
                    message: String::from("failed to find paths"),
                    part: Some(Part::One),
                })
        })
        .transpose()?;

    Ok(Solution::displayed(part_one, part_two))
}
