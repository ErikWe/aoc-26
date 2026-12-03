use std::fmt::{self, Display};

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

    pub fn set_cell(&mut self, x: usize, y: usize, value: T) -> Result<(), NoSuchCellError> {
        let index = self.get_index(x, y).ok_or(NoSuchCellError {
            x,
            y,
            grid_width: self.width,
            grid_height: self.height,
        })?;

        self.values[index] = value;

        Ok(())
    }

    pub fn get_cell(&self, x: usize, y: usize) -> Option<T> {
        let index = self.get_index(x, y)?;

        Some(self.values[index])
    }

    fn get_index(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.width || y >= self.height {
            None
        } else {
            Some(x + y * self.width)
        }
    }
}
