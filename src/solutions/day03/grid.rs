use crate::util::{
    self,
    grid::{GridCell, NoSuchCellError},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grid {
    inner_grid: util::grid::Grid<bool>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            inner_grid: util::grid::Grid::new(width, height, false),
        }
    }

    pub fn width(&self) -> usize {
        self.inner_grid.width
    }

    pub fn height(&self) -> usize {
        self.inner_grid.height
    }

    pub fn mark_tree(&mut self, cell: GridCell) -> Result<(), NoSuchCellError> {
        self.inner_grid.set_cell(cell, true)
    }

    pub fn is_tree(&self, cell: GridCell) -> Option<bool> {
        self.inner_grid.get_cell(cell)
    }

    pub fn get_trees(&self) -> impl Iterator<Item = GridCell> {
        self.inner_grid
            .get_cells()
            .filter(|v| v.value)
            .map(|v| v.cell)
    }
}
