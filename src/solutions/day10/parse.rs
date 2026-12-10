use std::fmt::{self, Display};

use regex::Regex;

use crate::{
    solutions::day10::{GridState, Tile, grid::Grid},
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

pub fn parse_grids(text: &str) -> Result<Vec<GridState>, ParseError> {
    let re = Regex::new(r"\r?\n\s*\r?\n").unwrap();

    re.split(text.trim())
        .filter(|s| !s.trim().is_empty())
        .map(parse_grid)
        .collect()
}

fn parse_grid(text: &str) -> Result<GridState, ParseError> {
    let height = read_height(text);

    let mut grid = Grid::new_empty(read_width(text), height);
    let mut robots = Vec::new();

    for (line_index, line) in text.lines().enumerate() {
        for (character_index, character) in line.chars().enumerate() {
            let tile = parse_tile(character).ok_or(ParseError::Tile { character })?;

            grid.set_cell(
                GridCell {
                    x: character_index,
                    y: height - line_index - 1,
                },
                tile,
            )
            .map_err(|_| ParseError::NonRectangular)?;

            if character == '@' {
                robots.push(GridCell {
                    x: character_index,
                    y: height - line_index - 1,
                });
            }
        }
    }

    Ok(GridState { grid, robots })
}

fn parse_tile(character: char) -> Option<Tile> {
    let tile = match character {
        '#' => Tile::Crystal,
        '.' | '@' => Tile::Path,
        'S' => Tile::Shelter,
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
