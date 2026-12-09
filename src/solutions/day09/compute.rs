use crate::solutions::day09::{Tile, grid::Grid};

pub fn compute_print_time(grid: &Grid) -> usize {
    let mut time = 0;

    for cell_value in grid.get_cells() {
        let base_factor = match cell_value.value {
            Tile::Unresolved | Tile::Obstructed => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::DownRight => 5,
            Tile::DownLeft => 7,
            Tile::UpRight => 11,
            Tile::UpLeft => 13,
        };

        let position_factor =
            1 + cell_value.cell.x * 1000 + (grid.height() - cell_value.cell.y - 1);

        time += base_factor * position_factor;
    }

    time
}

#[cfg(test)]
mod tests {
    use crate::solutions::day09::parse;

    #[test]
    fn compute_print_time_example1() {
        let grid = parse::parse_grid(
            "F-7#F7\n\
            L.....\n\
            F..JF.\n\
            L..7..\n\
            F.....\n\
            L-J#LJ",
        )
        .unwrap();

        let result = super::compute_print_time(&grid);

        assert_eq!(result, 290521);
    }

    #[test]
    fn compute_print_time_example2() {
        let grid = parse::parse_grid(
            "F-7\n\
            |#|\n\
            L-J",
        )
        .unwrap();

        let result = super::compute_print_time(&grid);

        assert_eq!(result, 50104);
    }
}
