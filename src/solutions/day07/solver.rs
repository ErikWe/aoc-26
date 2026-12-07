use crate::{
    Part, Solution, SolverConfig,
    solutions::day07::{Coordinate, parse, search::Search},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let locations = parse::parse_locations(input).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let mut search = Search::new(&locations);

    let part_one = config
        .require_part_one
        .then(|| {
            search
                .find("SHOVEL")
                .map(display_coordinate)
                .ok_or(SolverError::NoSolutionFound {
                    message: String::from("could not locate SHOVEL"),
                    part: Some(Part::One),
                })
        })
        .transpose()?;

    let part_two = config
        .require_part_two
        .then(|| {
            search
                .find("X")
                .map(display_coordinate)
                .ok_or(SolverError::NoSolutionFound {
                    message: String::from("could not locate X"),
                    part: Some(Part::Two),
                })
        })
        .transpose()?;

    Ok(Solution::displayed(part_one, part_two))
}

fn display_coordinate(coordinate: Coordinate) -> String {
    format!("{},{}", coordinate.x, coordinate.y)
}
