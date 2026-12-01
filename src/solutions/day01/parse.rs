use std::{
    fmt::{self, Display},
    num::ParseIntError,
};

#[derive(Debug)]
pub struct ParseError {
    pub inner_error: ParseIntError,
    pub line_index: usize,
}

impl Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "could not parse id (line {}): {}",
            self.line_index + 1,
            self.inner_error
        )
    }
}

impl std::error::Error for ParseError {}

pub fn parse_ids(text: &str) -> Result<Vec<u32>, ParseError> {
    text.lines()
        .enumerate()
        .map(|(i, l)| {
            l.parse().map_err(|e| ParseError {
                inner_error: e,
                line_index: i,
            })
        })
        .collect()
}
