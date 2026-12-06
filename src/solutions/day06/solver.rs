use crate::{
    Solution, SolverConfig, solutions::day06::{construct_grid, grid::Coordinate, parse}, solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let connections = parse::parse_connections(input).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let grid = construct_grid::construct_grid(&connections).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let part_one = config
        .require_part_one
        .then_some(grid.get_center())
        .flatten();

    let part_two = config.require_part_two.then_some(grid.get_by_id("2026").map(display_coordinate)).flatten();

    Ok(Solution::displayed(part_one, part_two))
}

fn display_coordinate(coordinate: Coordinate) -> String {
    format!("{},{}", coordinate.x, coordinate.y)
}
