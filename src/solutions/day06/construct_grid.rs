use std::{
    collections::{HashMap, HashSet},
    fmt::{self, Display},
};

use crate::solutions::day06::grid::{Coordinate, Grid};

#[derive(Debug)]
pub struct ConstructGridError {}

impl Display for ConstructGridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "could not construct grid")
    }
}

impl std::error::Error for ConstructGridError {}

pub fn construct_grid<'a, 'b>(
    connections: &'a HashMap<&'b str, HashSet<&'b str>>,
) -> Result<Grid<'b>, ConstructGridError> {
    let side_length = connections.len().isqrt();

    let mut grid = Grid::new(side_length);

    fill_bottom_left(connections, &mut grid)?;

    let mut iteration = 0;

    while iteration + 2 < side_length {
        let bottom_right = grid
            .get_by_coordinate(Coordinate {
                x: iteration + 1,
                y: 0,
            })
            .ok_or(ConstructGridError {})?;

        let bottom = get_neighbor_not_in_grid(bottom_right, connections, &grid)
            .ok_or(ConstructGridError {})?;

        grid.insert(
            bottom,
            Coordinate {
                x: iteration + 2,
                y: 0,
            },
        );

        let top_left = grid
            .get_by_coordinate(Coordinate {
                x: 0,
                y: iteration + 1,
            })
            .ok_or(ConstructGridError {})?;

        let left =
            get_neighbor_not_in_grid(top_left, connections, &grid).ok_or(ConstructGridError {})?;

        grid.insert(
            left,
            Coordinate {
                x: 0,
                y: iteration + 2,
            },
        );

        for y in 1..=(iteration + 1) {
            let bottom = grid
                .get_by_coordinate(Coordinate {
                    x: iteration + 2,
                    y: y - 1,
                })
                .ok_or(ConstructGridError {})?;

            let left = grid
                .get_by_coordinate(Coordinate {
                    x: iteration + 1,
                    y,
                })
                .ok_or(ConstructGridError {})?;

            let current = get_common_neighbor_not_in_grid(bottom, left, connections, &grid)
                .ok_or(ConstructGridError {})?;

            grid.insert(
                current,
                Coordinate {
                    x: iteration + 2,
                    y,
                },
            );
        }

        for x in 1..=(iteration + 2) {
            let left = grid
                .get_by_coordinate(Coordinate {
                    x: x - 1,
                    y: iteration + 2,
                })
                .ok_or(ConstructGridError {})?;

            let bottom = grid
                .get_by_coordinate(Coordinate {
                    x,
                    y: iteration + 1,
                })
                .ok_or(ConstructGridError {})?;

            let current = get_common_neighbor_not_in_grid(left, bottom, connections, &grid)
                .ok_or(ConstructGridError {})?;

            grid.insert(
                current,
                Coordinate {
                    x,
                    y: iteration + 2,
                },
            );
        }

        iteration += 1;
    }

    transform_grid(&mut grid)?;

    Ok(grid)
}

fn fill_bottom_left<'a>(
    connections: &HashMap<&'a str, HashSet<&'a str>>,
    grid: &mut Grid<'a>,
) -> Result<(), ConstructGridError> {
    let (bottom_left, bottom_left_neighbors) = connections
        .iter()
        .filter(|(_, targets)| targets.len() == 2)
        .next()
        .ok_or(ConstructGridError {})?;

    grid.insert(bottom_left, Coordinate { x: 0, y: 0 });

    for (index, neighbor) in bottom_left_neighbors.iter().enumerate() {
        let coordinate = if index == 0 {
            Coordinate { x: 1, y: 0 }
        } else {
            Coordinate { x: 0, y: 1 }
        };

        grid.insert(neighbor, coordinate);
    }

    let right = grid
        .get_by_coordinate(Coordinate { x: 1, y: 0 })
        .ok_or(ConstructGridError {})?;

    let top = grid
        .get_by_coordinate(Coordinate { x: 0, y: 1 })
        .ok_or(ConstructGridError {})?;

    let top_right = get_common_neighbor_not_in_grid(right, top, connections, grid)
        .ok_or(ConstructGridError {})?;

    grid.insert(top_right, Coordinate { x: 1, y: 1 });

    Ok(())
}

fn get_neighbor_not_in_grid<'a>(
    id: &'a str,
    connections: &HashMap<&'a str, HashSet<&'a str>>,
    grid: &Grid<'a>,
) -> Option<&'a str> {
    let Some(neighbors) = connections.get(id) else {
        return None;
    };

    for neighbor in neighbors {
        if !grid.contains_id(neighbor) {
            return Some(*neighbor);
        }
    }

    None
}

fn get_common_neighbor_not_in_grid<'a>(
    a_id: &'a str,
    b_id: &'a str,
    connections: &HashMap<&'a str, HashSet<&'a str>>,
    grid: &Grid<'a>,
) -> Option<&'a str> {
    let Some(a_neighbors) = connections.get(a_id) else {
        return None;
    };

    let Some(b_neighbors) = connections.get(b_id) else {
        return None;
    };

    for a_neighbor in a_neighbors {
        if b_neighbors.contains(a_neighbor) && !grid.contains_id(a_neighbor) {
            return Some(*a_neighbor);
        }
    }

    None
}

fn transform_grid<'a>(grid: &'a mut Grid) -> Result<(), ConstructGridError> {
    translate_align_grid(grid)?;

    if is_grid_aligned(grid) {
        return Ok(());
    }

    for _ in 0..3 {
        grid.rotate();
        translate_align_grid(grid)?;

        if is_grid_aligned(grid) {
            return Ok(());
        }
    }

    grid.reflect();

    translate_align_grid(grid)?;

    if is_grid_aligned(grid) {
        return Ok(());
    }

    for _ in 0..3 {
        grid.rotate();
        translate_align_grid(grid)?;

        if is_grid_aligned(grid) {
            return Ok(());
        }
    }

    Err(ConstructGridError {})
}

fn translate_align_grid<'a>(grid: &'a mut Grid) -> Result<(), ConstructGridError> {
    grid.set_x_translation(0);
    grid.set_y_translation(0);

    let one = grid.get_by_id("1").ok_or(ConstructGridError {})?;

    if one.x > 47 {
        return Ok(());
    }

    if one.y > 30 {
        return Ok(());
    }

    grid.set_x_translation(47 - one.x);
    grid.set_y_translation(30 - one.y);

    Ok(())
}

fn is_grid_aligned(grid: &Grid) -> bool {
    grid
        .get_by_coordinate(Coordinate { x: 47, y: 30 })
        .map(|&id| id == "1")
        .unwrap_or(false)
        && grid
            .get_by_coordinate(Coordinate { x: 29, y: 59 })
            .map(|&id| id == "2")
        .unwrap_or(false)
        && grid
            .get_by_coordinate(Coordinate { x: 56, y: 35 })
            .map(|&id| id == "3")
        .unwrap_or(false)
}
