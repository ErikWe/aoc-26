use crate::{
    Solution, SolverConfig,
    solutions::day08::{Parameters, compute, parse},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let parameters = parse::parse_parameters(input).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let part_one = config
        .require_part_one
        .then(|| compute::generate_password(&parameters));

    let part_two = config.require_part_two.then(|| {
        let parameters = Parameters {
            seed: parameters.seed,
            start: parameters.start + 100000000000000,
            length: parameters.length,
        };

        compute::generate_password(&parameters)
    });

    Ok(Solution::displayed(part_one, part_two))
}
