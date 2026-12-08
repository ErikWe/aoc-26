use crate::solutions::day08::Parameters;

pub fn generate_password(parameters: &Parameters) -> String {
    let mut result = String::with_capacity(parameters.length as usize);

    for index in (parameters.start - 1)..(parameters.start + parameters.length - 1) {
        result.push(get_expansion_character(index as usize, parameters.seed));
    }

    result
}

fn get_expansion_character(index: usize, seed: &str) -> char {
    if let Some(char) = seed.chars().nth(index) {
        return char;
    }

    let mut steps = ((8 * (index - seed.len() + 1) + 1).isqrt() - 1) / 2 + 1;

    let mut previous_length = seed.len() + (steps - 1) * steps / 2;

    if previous_length == index + 1 {
        steps -= 1;
        previous_length = seed.len() + (steps - 1) * steps / 2;
    }

    get_expansion_character(2 * (steps - 1) + previous_length - index, seed)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(Parameters { seed: "abcde", start: 60, length: 8 }, "dceacbed")]
    fn generate_password(#[case] parameters: Parameters, #[case] expected: &str) {
        let result = super::generate_password(&parameters);

        assert_eq!(result, expected);
    }
}
