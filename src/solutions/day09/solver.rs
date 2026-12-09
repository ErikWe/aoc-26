use crate::{
    Part, Solution, SolverConfig,
    solutions::day09::{compute, parse, resolve},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let grid = parse::parse_grid(input).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let part_one = config
        .require_part_one
        .then(|| {
            let resolved = resolve::resolve_grid(&grid).ok_or_else(|| SolverError::NoSolution {
                message: String::from("grid could not be resolved"),
                part: Some(Part::One),
            })?;

            Ok(compute::compute_print_time(&resolved))
        })
        .transpose()?;

    Ok(Solution::displayed(part_one, None::<u32>))
}
