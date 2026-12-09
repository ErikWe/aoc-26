use std::fmt::{self, Display};

use crate::{
    solutions::day09::{Tile, grid::Grid},
    util::grid::GridCell,
};

#[derive(Debug)]
pub enum ParseError {
    NonRectangular,
    Tile { character: char },
}

impl Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::NonRectangular => write!(f, "expected rectangular grid"),
            ParseError::Tile { character } => {
                write!(f, "could not parse tile from \"{character}\"")
            }
        }
    }
}

impl std::error::Error for ParseError {}

pub fn parse_grid(text: &str) -> Result<Grid, ParseError> {
    let mut grid = Grid::new_unresolved(read_width(text), read_height(text));

    for (line_index, line) in text.lines().enumerate() {
        for (character_index, character) in line.chars().enumerate() {
            let tile = parse_tile(character).ok_or(ParseError::Tile { character })?;

            grid.set_cell(
                GridCell {
                    x: character_index,
                    y: grid.height() - line_index - 1,
                },
                tile,
            )
            .map_err(|_| ParseError::NonRectangular)?;
        }
    }

    Ok(grid)
}

fn parse_tile(character: char) -> Option<Tile> {
    let tile = match character {
        '#' => Tile::Obstructed,
        '.' => Tile::Unresolved,
        '|' => Tile::Vertical,
        '-' => Tile::Horizontal,
        'F' => Tile::DownRight,
        '7' => Tile::DownLeft,
        'L' => Tile::UpRight,
        'J' => Tile::UpLeft,
        _ => return None,
    };

    Some(tile)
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
