use std::{
    collections::HashMap,
    fmt::{self, Display},
};

use crate::solutions::day07::{Coordinate, Location};

#[derive(Debug)]
pub struct ParseError<'a> {
    input_text: &'a str,
}

impl Display for ParseError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "could not parse location from \"{}\"", self.input_text)
    }
}

impl std::error::Error for ParseError<'_> {}

#[derive(Debug, Eq, PartialEq)]
struct Instruction<'a> {
    id: &'a str,
    location: Location<'a>,
}

pub fn parse_locations(text: &str) -> Result<HashMap<&str, Vec<Location<'_>>>, ParseError<'_>> {
    let mut locations: HashMap<&str, Vec<_>> = HashMap::new();

    for line in text.lines() {
        let instruction = parse_instruction(line)?;

        locations
            .entry(instruction.id)
            .or_default()
            .push(instruction.location);
    }

    Ok(locations)
}

fn parse_instruction(text: &str) -> Result<Instruction<'_>, ParseError<'_>> {
    let components: Vec<&str> = text.split_whitespace().collect();

    let location = match components[1..] {
        ["is", "at", coordinate] => {
            let (x, y) = coordinate
                .split_once(",")
                .ok_or(ParseError { input_text: text })?;

            Location::Coordinate(Coordinate {
                x: x.parse().map_err(|_| ParseError { input_text: text })?,
                y: y.parse().map_err(|_| ParseError { input_text: text })?,
            })
        }
        ["is", "between", a, "and", b] => Location::Between { a, b },
        ["is", delta, "from", relative_to] => {
            let (delta_x, delta_y) = delta
                .split_once(",")
                .ok_or(ParseError { input_text: text })?;

            Location::Relative {
                delta_x: delta_x
                    .parse()
                    .map_err(|_| ParseError { input_text: text })?,
                delta_y: delta_y
                    .parse()
                    .map_err(|_| ParseError { input_text: text })?,
                relative_to,
            }
        }
        _ => return Err(ParseError { input_text: text }),
    };

    Ok(Instruction {
        id: components.first().ok_or(ParseError { input_text: text })?,
        location,
    })
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("A is at 10606,13707", Instruction { id: "A", location: Location::Coordinate(Coordinate { x: 10606, y: 13707 }) })]
    #[case("B is +17,-161 from A", Instruction { id: "B", location: Location::Relative { delta_x: 17, delta_y: -161, relative_to: "A" } })]
    #[case("C is -91,+60 from D", Instruction { id: "C", location: Location::Relative { delta_x: -91, delta_y: 60, relative_to: "D" } })]
    #[case("E is at 10379,13888", Instruction { id: "E", location: Location::Coordinate(Coordinate { x: 10379, y: 13888 }) })]
    #[case("G is +0,-0 from H", Instruction { id: "G", location: Location::Relative { delta_x: 0, delta_y: 0, relative_to: "H" } })]
    #[case("SHOVEL is between F and C", Instruction { id: "SHOVEL", location: Location::Between { a: "F", b: "C" } })]
    #[case("F is at 9960,13817", Instruction { id: "F", location: Location::Coordinate(Coordinate { x: 9960, y: 13817 }) })]
    #[case("D is between E and B", Instruction { id: "D", location: Location::Between { a: "E", b: "B" } })]
    fn parse_instruction(#[case] text: &str, #[case] expected: Instruction) {
        let result = super::parse_instruction(text).unwrap();

        assert_eq!(result, expected);
    }
}
