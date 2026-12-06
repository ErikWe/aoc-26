use crate::{
    Part, Solution, SolverConfig,
    solutions::day06::{compute, parse},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let connections = parse::parse_connections(input).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let part_one = config
        .require_part_one
        .then(|| {
            compute::find_center_light(&connections).ok_or(SolverError::NoSolution {
                message: String::from("did not find a center light"),
                part: Some(Part::One),
            })
        })
        .transpose()?;

    Ok(Solution::displayed(part_one, None::<u32>))
}
