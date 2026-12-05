use crate::{
    Solution, SolverConfig,
    solutions::day05::{compute, parse},
    solver::SolverError,
};

pub fn solve(input: &str, config: SolverConfig) -> Result<Solution, SolverError> {
    let buttons = parse::parse_buttons(input).map_err(|e| SolverError::Input {
        message: e.to_string(),
    })?;

    let part_one = config
        .require_part_one
        .then(|| compute::sum_up_to_n_button_presses(&buttons, 3));

    let part_two = config
        .require_part_two
        .then(|| compute::sum_all_possible_numbers(&buttons));

    Ok(Solution::displayed(part_one, part_two))
}
