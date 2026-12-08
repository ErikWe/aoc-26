use std::fmt::{self, Display};

use crate::solutions::day08::Parameters;

#[derive(Debug)]
pub enum ParseError<'a> {
    Format,
    Component { input_text: &'a str },
}

impl Display for ParseError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Format => write!(f, "could not parse parameters"),
            ParseError::Component { input_text } => {
                write!(f, "could not parse parameter from \"{input_text}\"")
            }
        }
    }
}

impl std::error::Error for ParseError<'_> {}

pub fn parse_parameters(text: &str) -> Result<Parameters<'_>, ParseError<'_>> {
    let mut lines = text.lines();

    let seed = extract_parameter_value(lines.next().ok_or(ParseError::Format)?)?;
    let start = parse_parameter_value(lines.next().ok_or(ParseError::Format)?)?;
    let length = parse_parameter_value(lines.next().ok_or(ParseError::Format)?)?;

    Ok(Parameters {
        seed,
        start,
        length,
    })
}

fn parse_parameter_value(text: &str) -> Result<u64, ParseError<'_>> {
    extract_parameter_value(text)?
        .parse()
        .map_err(|_| ParseError::Component { input_text: text })
}

fn extract_parameter_value(text: &str) -> Result<&str, ParseError<'_>> {
    text.split_once(": ")
        .map(|(_, value)| value)
        .ok_or(ParseError::Component { input_text: text })
}
