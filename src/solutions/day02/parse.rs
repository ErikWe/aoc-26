use std::fmt::{self, Display};

#[derive(Debug)]
pub struct ParseError {
    pub character: char,
}

impl Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "could not parse waypoint from \"{}\"", self.character,)
    }
}

impl std::error::Error for ParseError {}

pub fn parse_waypoint_indices(text: &str) -> Result<Vec<u32>, ParseError> {
    text.chars()
        .map(|character| {
            parse_waypoint_index(character)
                .ok_or_else(|| ParseError { character })
        })
        .collect()
}

fn parse_waypoint_index(character: char) -> Option<u32> {
    let waypoint_index = match character {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => return None,
    };

    Some(waypoint_index)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", vec![1, 4, 4, 5, 4])]
    fn parse_program(#[case] text: &str, #[case] expected: Vec<u32>) {
        let result = super::parse_waypoint_indices(text).unwrap();

        assert_eq!(result, expected);
    }
}
