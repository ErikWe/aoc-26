use std::collections::{HashMap, HashSet};

use crate::solutions::day07::{Coordinate, Location};

pub struct Search<'a, 'b> {
    locations: &'a HashMap<&'b str, Vec<Location<'b>>>,
    resolved: HashMap<&'b str, Coordinate>,
}

impl<'a, 'b> Search<'a, 'b> {
    pub fn new(locations: &'a HashMap<&'b str, Vec<Location<'b>>>) -> Self {
        Self {
            locations,
            resolved: HashMap::new(),
        }
    }

    pub fn find(&mut self, id: &'b str) -> Option<Coordinate> {
        self.explore(id, &mut HashSet::new())
    }

    fn explore(&mut self, id: &'b str, visited: &mut HashSet<&'b str>) -> Option<Coordinate> {
        if let Some(&coordinate) = self.resolved.get(id) {
            return Some(coordinate);
        }

        if visited.contains(id) {
            return None;
        }

        visited.insert(id);

        let locations = self.locations.get(id)?;

        for location in locations {
            let coordinate = match location {
                Location::Coordinate(coordinate) => *coordinate,
                Location::Relative {
                    delta_x,
                    delta_y,
                    relative_to,
                } => {
                    let Some(relative_to) = self.explore(relative_to, visited) else {
                        continue;
                    };

                    Coordinate {
                        x: relative_to.x.checked_add_signed(*delta_x)?,
                        y: relative_to.y.checked_add_signed(*delta_y)?,
                    }
                }
                Location::Between { a, b } => {
                    let Some(a) = self.explore(a, visited) else {
                        continue;
                    };

                    let Some(b) = self.explore(b, visited) else {
                        continue;
                    };

                    Coordinate {
                        x: a.x.midpoint(b.x),
                        y: a.y.midpoint(b.y),
                    }
                }
            };

            self.resolved.insert(id, coordinate);

            visited.remove(id);

            return Some(coordinate);
        }

        visited.remove(id);

        None
    }
}
