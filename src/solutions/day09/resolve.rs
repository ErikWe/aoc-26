use crate::{
    solutions::day09::{Tile, grid::Grid},
    util::grid::GridCell,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Direction {
    Right,
    Left,
    Up,
    Down,
}

pub fn resolve_grid(grid: &Grid) -> Option<Grid> {
    let mut grid = grid.clone();

    loop {
        let initial_unresolved_count = grid.unresolved_count();

        for unresolved_cell in grid.get_unresolved().collect::<Vec<_>>() {
            let resolved = resolve_cell(&grid, unresolved_cell)?;

            grid.set_cell(unresolved_cell, resolved)
                .expect("cell is within grid");
        }

        if grid.unresolved_count() == initial_unresolved_count {
            break;
        }
    }

    Some(grid)
}

fn resolve_cell(grid: &Grid, cell: GridCell) -> Option<Tile> {
    let forced_directions: Vec<_> = get_forced_directions(grid, &cell).collect();

    let forced_tile = directions_to_tile(&forced_directions)?;

    if forced_tile != Tile::Unresolved {
        return Some(forced_tile);
    }

    let allowed_directions: Vec<_> = get_allowed_directions(grid, &cell).collect();

    if allowed_directions.len() > 2 {
        return Some(Tile::Unresolved);
    }

    directions_to_tile(&allowed_directions)
}

fn get_neighbor_cell(grid: &Grid, cell: GridCell, direction: Direction) -> Option<GridCell> {
    let neighbor = match direction {
        Direction::Right => GridCell {
            x: cell.x + 1,
            y: cell.y,
        },
        Direction::Left => GridCell {
            x: cell.x.checked_sub(1)?,
            y: cell.y,
        },
        Direction::Up => GridCell {
            x: cell.x,
            y: cell.y + 1,
        },
        Direction::Down => GridCell {
            x: cell.x,
            y: cell.y.checked_sub(1)?,
        },
    };

    if neighbor.x >= grid.width() || neighbor.y >= grid.height() {
        return None;
    }

    Some(neighbor)
}

fn get_neighbor_tile(grid: &Grid, cell: GridCell, direction: Direction) -> Option<Tile> {
    grid.get_cell(get_neighbor_cell(grid, cell, direction)?)
}

fn directions_to_tile(directions: &[Direction]) -> Option<Tile> {
    if directions.len() > 2 {
        return None;
    }

    if directions.len() < 2 {
        return Some(Tile::Unresolved);
    }

    Some(
        match (
            directions.contains(&Direction::Right),
            directions.contains(&Direction::Left),
            directions.contains(&Direction::Up),
            directions.contains(&Direction::Down),
        ) {
            (true, true, _, _) => Tile::Horizontal,
            (true, _, true, _) => Tile::UpRight,
            (true, _, _, true) => Tile::DownRight,
            (_, true, true, _) => Tile::UpLeft,
            (_, true, _, true) => Tile::DownLeft,
            (_, _, true, true) => Tile::Vertical,
            _ => Tile::Unresolved,
        },
    )
}

fn get_forced_directions(grid: &Grid, cell: &GridCell) -> impl Iterator<Item = Direction> {
    Direction::ALL.into_iter().filter(|&direction| {
        get_neighbor_tile(grid, *cell, direction)
            .is_some_and(|tile| tile.forced_connections().contains(&direction.reverse()))
    })
}

fn get_allowed_directions(grid: &Grid, cell: &GridCell) -> impl Iterator<Item = Direction> {
    Direction::ALL.into_iter().filter(|&direction| {
        get_neighbor_tile(grid, *cell, direction)
            .is_some_and(|tile| tile.allowed_connections().contains(&direction.reverse()))
    })
}

impl Tile {
    fn allowed_connections(&self) -> &'static [Direction] {
        match self {
            Tile::Obstructed => &[],
            Tile::Unresolved => &[
                Direction::Right,
                Direction::Left,
                Direction::Up,
                Direction::Down,
            ],
            Tile::Vertical => &[Direction::Up, Direction::Down],
            Tile::Horizontal => &[Direction::Right, Direction::Left],
            Tile::UpRight => &[Direction::Up, Direction::Right],
            Tile::UpLeft => &[Direction::Up, Direction::Left],
            Tile::DownRight => &[Direction::Down, Direction::Right],
            Tile::DownLeft => &[Direction::Down, Direction::Left],
        }
    }

    fn forced_connections(&self) -> &'static [Direction] {
        if matches!(self, Tile::Obstructed | Tile::Unresolved) {
            &[]
        } else {
            self.allowed_connections()
        }
    }
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Right,
        Direction::Left,
        Direction::Up,
        Direction::Down,
    ];

    fn reverse(&self) -> Direction {
        match self {
            Direction::Right => Direction::Left,
            Direction::Left => Direction::Right,
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::solutions::day09::parse;

    #[test]
    fn resolve_grid() {
        let grid = parse::parse_grid(
            "...#..\n\
            ......\n\
            F...F.\n\
            L..7..\n\
            ......\n\
            ...#..",
        )
        .unwrap();

        let expected = parse::parse_grid(
            "F-7#F7\n\
            L.....\n\
            F..JF.\n\
            L..7..\n\
            F.....\n\
            L-J#LJ",
        )
        .unwrap();

        let result = super::resolve_grid(&grid).unwrap();

        assert_eq!(result, expected);
    }
}
