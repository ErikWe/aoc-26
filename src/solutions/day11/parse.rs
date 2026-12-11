use std::fmt::{self, Display};

use crate::solutions::day11::{Condition, Instruction, Operation};

#[derive(Debug)]
pub struct ParseError<'a> {
    input_text: &'a str,
}

impl Display for ParseError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "could not parse instruction from \"{}\"",
            self.input_text
        )
    }
}

impl std::error::Error for ParseError<'_> {}

pub fn parse_instructions(text: &str) -> Result<Vec<Instruction>, ParseError<'_>> {
    text.trim()
        .lines()
        .map(|text| parse_instruction(text).ok_or(ParseError { input_text: text }))
        .collect()
}

fn parse_instruction(text: &str) -> Option<Instruction> {
    let (_, instruction) = text.split_once("acc = ")?;

    if let Some((operation, condition)) = instruction.split_once(" if ") {
        return Some(Instruction {
            operation: parse_operation(operation)?,
            condition: Some(parse_condition(condition)?),
        });
    }

    Some(Instruction {
        operation: parse_operation(instruction)?,
        condition: None,
    })
}

fn parse_operation(text: &str) -> Option<Operation> {
    if let Some((_, value)) = text.split_once(" + ") {
        return Some(Operation::Add {
            value: value.parse().ok()?,
        });
    }

    if let Some((value, _)) = text.split_once(" - ") {
        return Some(Operation::SubtractFrom {
            value: value.parse().ok()?,
        });
    }

    None
}

fn parse_condition(text: &str) -> Option<Condition> {
    if let Some((_, value)) = text.split_once(" < ") {
        return Some(Condition::LessThan {
            value: value.parse().ok()?,
        });
    }

    if let Some((_, value)) = text.split_once(" > ") {
        return Some(Condition::GreaterThan {
            value: value.parse().ok()?,
        });
    }

    None
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("acc = acc + 48 if acc < 460", Instruction { operation: Operation::Add { value: 48 }, condition: Some(Condition::LessThan { value: 460 }) })]
    #[case("acc = 1538 - acc", Instruction { operation: Operation::SubtractFrom { value: 1538 }, condition: None })]
    fn parse_instruction(#[case] text: &str, #[case] expected: Instruction) {
        let result = super::parse_instruction(text).unwrap();

        assert_eq!(result, expected);
    }

    #[rstest]
    #[case("acc + 48", Operation::Add { value: 48 })]
    #[case("1538 - acc", Operation::SubtractFrom { value: 1538 })]
    fn parse_operation(#[case] text: &str, #[case] expected: Operation) {
        let result = super::parse_operation(text).unwrap();

        assert_eq!(result, expected);
    }

    #[rstest]
    #[case("acc < 460", Condition::LessThan { value: 460 })]
    #[case("acc > 1055", Condition::GreaterThan { value: 1055 })]
    fn parse_condition(#[case] text: &str, #[case] expected: Condition) {
        let result = super::parse_condition(text).unwrap();

        assert_eq!(result, expected);
    }
}
