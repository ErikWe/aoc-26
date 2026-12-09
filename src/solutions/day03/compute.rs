use crate::{solutions::day03::grid::Grid, util::grid::GridCell};

pub fn count_grid_aligned_squares(grid: &Grid) -> u32 {
    let mut count = 0;

    for origin_x in 0..(grid.width() - 1) {
        for origin_y in 0..(grid.height() - 1) {
            if !is_tree(grid, origin_x, origin_y) {
                continue;
            }

            let maximum_side_length =
                (grid.width() - origin_x - 1).min(grid.height() - origin_y - 1);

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

pub fn count_all_squares(grid: &Grid) -> u32 {
    let mut count = 0;

    for first_tree in grid.get_trees() {
        for second_tree in grid.get_trees() {
            if first_tree.x >= second_tree.x || first_tree.y > second_tree.y {
                continue;
            }

            let delta_x = second_tree.x - first_tree.x;
            let delta_y = second_tree.y - first_tree.y;

            if first_tree.x + delta_y >= grid.width()
                || delta_x > first_tree.y
                || second_tree.x + delta_y >= grid.width()
                || delta_x > second_tree.y
            {
                continue;
            }

            if is_tree(grid, first_tree.x + delta_y, first_tree.y - delta_x)
                && is_tree(grid, second_tree.x + delta_y, second_tree.y - delta_x)
            {
                count += 1;
            }
        }
    }

    count
}

fn is_tree(grid: &Grid, x: usize, y: usize) -> bool {
    grid.is_tree(GridCell { x, y })
        .expect("cell is within grid")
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
        );

        for (x, y) in tree_cells {
            grid.mark_tree(GridCell { x, y }).unwrap();
        }

        let result = super::count_grid_aligned_squares(&grid);

        assert_eq!(result, expected);
    }

    #[rstest]
    #[case(vec![(0, 0), (4, 0), (0, 4), (4, 4)], 1)]
    #[case(vec![(1, 0), (4, 1), (0, 3), (3, 4)], 1)]
    #[case(vec![(0, 0), (3, 0), (6, 0), (0, 3), (3, 3), (6, 3), (0, 6), (3, 6), (6, 6)], 6)]
    fn count_all_squares(#[case] tree_cells: Vec<(usize, usize)>, #[case] expected: u32) {
        let mut grid = Grid::new(
            tree_cells.iter().map(|(x, _)| x).max().unwrap() + 1,
            tree_cells.iter().map(|(_, y)| y).max().unwrap() + 1,
        );

        for (x, y) in tree_cells {
            grid.mark_tree(GridCell { x, y }).unwrap();
        }

        let result = super::count_all_squares(&grid);

        assert_eq!(result, expected);
    }
}
