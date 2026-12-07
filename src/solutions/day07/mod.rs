mod parse;
mod search;
mod solver;

pub use solver::solve;

#[derive(Clone, Debug, Eq, PartialEq)]
enum Location<'a> {
    Coordinate(Coordinate),
    Relative {
        delta_x: i32,
        delta_y: i32,
        relative_to: &'a str,
    },
    Between {
        a: &'a str,
        b: &'a str,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Coordinate {
    x: u32,
    y: u32,
}
