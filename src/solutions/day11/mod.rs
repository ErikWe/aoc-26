mod compute;
mod parse;
mod solver;

pub use solver::solve;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Operation {
    Add { value: i64 },
    SubtractFrom { value: i64 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Condition {
    GreaterThan { value: i64 },
    LessThan { value: i64 },
}
