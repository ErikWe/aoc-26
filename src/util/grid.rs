use std::fmt::{self, Display};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct GridCell {
    pub x: usize,
    pub y: usize,
}

pub struct CellValue<T> {
    pub cell: GridCell,
    pub value: T,
}

#[derive(Debug)]
pub struct NoSuchCellError {
    pub x: usize,
    pub y: usize,
    pub grid_width: usize,
    pub grid_height: usize,
}

impl Display for NoSuchCellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cell ({}, {}) does not exist in grid ({}, {})",
            self.x, self.y, self.grid_width, self.grid_height
        )
    }
}

impl std::error::Error for NoSuchCellError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    values: Vec<T>,
}

impl<T> Grid<T>
where
    T: Copy,
{
    pub fn new(width: usize, height: usize, default: T) -> Self {
        Self {
            width,
            height,
            values: vec![default; width * height],
        }
    }

    pub fn set_cell(&mut self, cell: GridCell, value: T) -> Result<(), NoSuchCellError> {
        let index = self.checked_cell_to_index(cell).ok_or(NoSuchCellError {
            x: cell.x,
            y: cell.y,
            grid_width: self.width,
            grid_height: self.height,
        })?;

        self.values[index] = value;

        Ok(())
    }

    pub fn get_cell(&self, cell: GridCell) -> Option<T> {
        let index = self.checked_cell_to_index(cell)?;

        Some(self.values[index])
    }

    pub fn get_cells(&self) -> impl Iterator<Item = CellValue<T>> {
        self.values
            .iter()
            .enumerate()
            .map(|(index, &value)| CellValue {
                cell: self.index_to_cell(index),
                value,
            })
    }

    fn checked_cell_to_index(&self, cell: GridCell) -> Option<usize> {
        if cell.x >= self.width || cell.y >= self.height {
            None
        } else {
            Some(self.cell_to_index(cell))
        }
    }

    fn cell_to_index(&self, cell: GridCell) -> usize {
        cell.x + cell.y * self.width
    }

    fn index_to_cell(&self, index: usize) -> GridCell {
        GridCell {
            x: index % self.width,
            y: index / self.width,
        }
    }
}
