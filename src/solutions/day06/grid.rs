use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Coordinate {
    pub x: usize,
    pub y: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Transform {
    rotations: u32,
    reflected: bool,
    translate_x: usize,
    translate_y: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grid<'a> {
    side_length: usize,
    by_id: HashMap<&'a str, Coordinate>,
    by_coordinate: HashMap<Coordinate, &'a str>,
    transform: Transform,
}

impl<'a> Grid<'a> {
    pub fn new(side_length: usize) -> Self {
        Self {
            side_length,
            by_id: HashMap::new(),
            by_coordinate: HashMap::new(),
            transform: Transform {
                rotations: 0,
                reflected: false,
                translate_x: 0,
                translate_y: 0,
            },
        }
    }

    pub fn side_length(&self) -> usize {
        self.side_length
    }

    pub fn get_by_id(&self, id: &'a str) -> Option<Coordinate> {
        Some(self.forward_transform_coordinate(*self.by_id.get(id)?)?)
    }

    pub fn get_by_coordinate(&self, coordinate: Coordinate) -> Option<&&'a str> {
        self.by_coordinate
            .get(&self.backward_transform_coordinate(coordinate)?)
    }

    pub fn get_center(&self) -> Option<&&'a str> {
        self.by_coordinate
            .get(&Coordinate { x: self.side_length / 2, y: self.side_length / 2 })
    }

    pub fn contains_id(&self, id: &'a str) -> bool {
        self.by_id.contains_key(id)
    }

    pub fn insert(&mut self, id: &'a str, coordinate: Coordinate) {
        self.by_id.insert(id, coordinate);
        self.by_coordinate.insert(coordinate, id);
    }

    pub fn rotate(&mut self) {
        self.transform.rotations += 1;
    }

    pub fn reflect(&mut self) {
        self.transform.reflected = !self.transform.reflected;
    }

    pub fn set_x_translation(&mut self, distance: usize) {
        self.transform.translate_x = distance;
    }

    pub fn set_y_translation(&mut self, distance: usize) {
        self.transform.translate_y = distance;
    }

    fn forward_transform_coordinate(&self, mut coordinate: Coordinate) -> Option<Coordinate> {
        if self.transform.reflected {
            coordinate = reflect_coordinate(coordinate, self.side_length)?;
        }

        for _ in 0..(self.transform.rotations % 4) {
            coordinate = rotate_coordinate(coordinate, self.side_length)?;
        }

        coordinate.x += self.transform.translate_x;
        coordinate.y += self.transform.translate_y;

        Some(coordinate)
    }

    fn backward_transform_coordinate(&self, mut coordinate: Coordinate) -> Option<Coordinate> {
        coordinate.x -= self.transform.translate_x;
        coordinate.y -= self.transform.translate_y;

        if self.transform.reflected {
            coordinate = reflect_coordinate(coordinate, self.side_length)?;
        }

        for _ in 0..((4 - (self.transform.rotations % 4)) % 4) {
            coordinate = rotate_coordinate(coordinate, self.side_length)?;
        }

        Some(coordinate)
    }
}

fn rotate_coordinate(coordinate: Coordinate, side_length: usize) -> Option<Coordinate> {
    if coordinate.x >= side_length {
        return None;
    }

    Some(Coordinate {
        x: coordinate.y,
        y: side_length - coordinate.x - 1,
    })
}

fn reflect_coordinate(coordinate: Coordinate, side_length: usize) -> Option<Coordinate> {
    if coordinate.x >= side_length {
        return None;
    }

    Some(Coordinate {
        x: side_length - coordinate.x - 1,
        y: coordinate.y,
    })
}
