use std::{
    fmt::{self, Display},
    num::ParseIntError,
};

use crate::solutions::day05::Button;

#[derive(Debug)]
pub enum ParseError<'a> {
    Format {
        input_text: &'a str,
    },
    ParseInt {
        input_text: &'a str,
        inner_error: ParseIntError,
    },
}

impl Display for ParseError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Format { input_text } => {
                write!(f, "could not parse button from \"{}\"", input_text)
            }
            ParseError::ParseInt {
                input_text,
                inner_error,
            } => write!(
                f,
                "could not parse button from \"{}\": {}",
                input_text, inner_error
            ),
        }
    }
}

impl std::error::Error for ParseError<'_> {}

pub fn parse_buttons(text: &str) -> Result<Vec<Button>, ParseError<'_>> {
    text.split_whitespace().map(parse_button).collect()
}

fn parse_button(button_text: &str) -> Result<Button, ParseError<'_>> {
    if button_text == "[oct]" {
        return Ok(Button::Octal);
    }

    if button_text == "[bksp]" {
        return Ok(Button::Remove);
    }

    let inner_button_text = button_text
        .strip_prefix("[")
        .and_then(|text| text.strip_suffix("]"))
        .ok_or(ParseError::Format {
            input_text: button_text,
        })?;

    let parse_value = |s: &str| {
        s.parse().map_err(|e| ParseError::ParseInt {
            input_text: button_text,
            inner_error: e,
        })
    };

    if let Some(value) = inner_button_text.strip_prefix('*') {
        return Ok(Button::Multiply {
            value: parse_value(value)?,
        });
    }

    if let Some(value) = inner_button_text.strip_prefix('/') {
        return Ok(Button::Divide {
            value: parse_value(value)?,
        });
    }

    if let Some((key, value)) = inner_button_text.split_once("->") {
        return Ok(Button::Replace {
            key: parse_value(key)?,
            value: parse_value(value)?,
        });
    }

    Ok(Button::Append {
        value: parse_value(inner_button_text)?,
    })
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("[9]", Button::Append { value: 9 })]
    #[case("[*9]", Button::Multiply { value: 9 })]
    #[case("[/2]", Button::Divide { value: 2 })]
    #[case("[1->9]", Button::Replace { key: 1, value: 9 })]
    #[case("[oct]", Button::Octal)]
    #[case("[bksp]", Button::Remove)]
    fn parse_button(#[case] text: &str, #[case] expected: Button) {
        let result = super::parse_button(text).unwrap();

        assert_eq!(result, expected);
    }
}
