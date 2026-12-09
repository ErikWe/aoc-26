use crate::{
    solutions::day09::Tile,
    util::{
        self,
        grid::{CellValue, GridCell, NoSuchCellError},
    },
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grid {
    inner_grid: util::grid::Grid<Tile>,
    unresolved_count: usize,
}

impl Grid {
    pub fn new_unresolved(width: usize, height: usize) -> Self {
        Self {
            inner_grid: util::grid::Grid::new(width, height, Tile::Unresolved),
            unresolved_count: width * height,
        }
    }

    pub fn width(&self) -> usize {
        self.inner_grid.width
    }

    pub fn height(&self) -> usize {
        self.inner_grid.height
    }

    pub fn unresolved_count(&self) -> usize {
        self.unresolved_count
    }

    pub fn set_cell(&mut self, cell: GridCell, tile: Tile) -> Result<(), NoSuchCellError> {
        let previous = self.get_cell(cell).ok_or(NoSuchCellError {
            x: cell.x,
            y: cell.y,
            grid_width: self.inner_grid.width,
            grid_height: self.inner_grid.height,
        })?;

        self.inner_grid.set_cell(cell, tile)?;

        if previous != tile {
            if previous == Tile::Unresolved {
                self.unresolved_count -= 1;
            }

            if tile == Tile::Unresolved {
                self.unresolved_count += 1;
            }
        }

        Ok(())
    }

    pub fn get_cell(&self, cell: GridCell) -> Option<Tile> {
        self.inner_grid.get_cell(cell)
    }

    pub fn get_cells(&self) -> impl Iterator<Item = CellValue<Tile>> {
        self.inner_grid.get_cells()
    }

    pub fn get_unresolved(&self) -> impl Iterator<Item = GridCell> {
        self.inner_grid
            .get_cells()
            .filter(|v| v.value == Tile::Unresolved)
            .map(|v| v.cell)
    }
}
