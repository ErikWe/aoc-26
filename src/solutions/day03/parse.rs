use std::fmt::{self, Display};

use crate::util::grid::Grid;

#[derive(Debug)]
pub enum ParseError {
    NonRectangular,
}

impl Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected rectangular grid")
    }
}

impl std::error::Error for ParseError {}

pub fn parse_grid(text: &str) -> Result<Grid<bool>, ParseError> {
    let mut grid = Grid::new(read_width(text), read_height(text), false);

    for (line_index, line) in text.lines().enumerate() {
        for (character_index, character) in line.chars().enumerate() {
            if character == '#' {
                grid.set_cell(character_index, line_index, true)
                    .map_err(|_| ParseError::NonRectangular)?;
            }
        }
    }

    Ok(grid)
}

fn read_width(text: &str) -> usize {
    let Some(first_line) = text.lines().next() else {
        return 0;
    };

    first_line.len()
}

fn read_height(text: &str) -> usize {
    text.lines().count()
}
