use crate::{
    solutions::day10::Tile,
    util::{
        self,
        grid::{GridCell, NoSuchCellError},
    },
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grid {
    inner_grid: util::grid::Grid<Tile>,
}

impl Grid {
    pub fn new_empty(width: usize, height: usize) -> Self {
        Self {
            inner_grid: util::grid::Grid::new(width, height, Tile::Path),
        }
    }

    pub fn set_cell(&mut self, cell: GridCell, tile: Tile) -> Result<(), NoSuchCellError> {
        self.inner_grid.set_cell(cell, tile)
    }

    pub fn get_cell(&self, cell: GridCell) -> Option<Tile> {
        self.inner_grid.get_cell(cell)
    }

    pub fn get_shelters(&self) -> impl Iterator<Item = GridCell> {
        self.inner_grid
            .get_cells()
            .filter(|v| v.value == Tile::Shelter)
            .map(|v| v.cell)
    }
}
