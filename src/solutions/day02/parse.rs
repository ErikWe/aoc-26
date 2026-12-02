use std::fmt::{self, Display};

use crate::solutions::day02::WaypointIndex;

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

pub fn parse_program(text: &str) -> Result<Vec<WaypointIndex>, ParseError> {
    text.chars()
        .map(|character| {
            parse_waypoint_index(character)
                .map(|index| WaypointIndex { index })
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

    use crate::solutions::day02::WaypointIndex;

    #[rstest]
    #[case("obbvb", vec![1, 4, 4, 5, 4])]
    fn parse_program(#[case] text: &str, #[case] expected_waypoint_indices: Vec<u32>) {
        let expected: Vec<WaypointIndex> = expected_waypoint_indices
            .into_iter()
            .map(|waypoint_index| WaypointIndex {
                index: waypoint_index,
            })
            .collect();

        let result = super::parse_program(text).unwrap();

        assert_eq!(result, expected);
    }
}
