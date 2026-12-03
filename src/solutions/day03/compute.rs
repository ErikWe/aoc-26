use crate::util::grid::Grid;

pub fn count_grid_aligned_sqares(grid: &Grid<bool>) -> u32 {
    let mut count = 0;

    for origin_x in 0..(grid.width - 1) {
        for origin_y in 0..(grid.height - 1) {
            if !is_tree(grid, origin_x, origin_y) {
                continue;
            }

            let maximum_side_length = (grid.width - origin_x - 1).min(grid.height - origin_y - 1);

            for offset in 1..=maximum_side_length {
                if is_tree(grid, origin_x + offset, origin_y)
                    && is_tree(grid, origin_x, origin_y + offset)
                    && is_tree(grid, origin_x + offset, origin_y + offset)
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn is_tree(grid: &Grid<bool>, x: usize, y: usize) -> bool {
    grid.get_cell(x, y).is_some_and(|v| v)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(vec![(0, 0), (4, 0), (0, 4), (4, 4)], 1)]
    #[case(vec![(1, 0), (4, 0), (1, 3), (4, 3)], 1)]
    #[case(vec![(0, 0), (4, 0), (1, 1), (2, 1), (1, 2), (2, 2), (0, 4), (4, 4)], 2)]
    fn count_grid_aligned_squares(#[case] tree_cells: Vec<(usize, usize)>, #[case] expected: u32) {
        let mut grid = Grid::new(
            tree_cells.iter().map(|(x, _)| x).max().unwrap() + 1,
            tree_cells.iter().map(|(_, y)| y).max().unwrap() + 1,
            false,
        );

        for (x, y) in tree_cells {
            grid.set_cell(x, y, true).unwrap();
        }

        let result = super::count_grid_aligned_sqares(&grid);

        assert_eq!(result, expected);
    }
}
