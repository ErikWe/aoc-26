use crate::solutions::day11::{Condition, Instruction, Operation};

pub fn perform_instructions(item_number: i64, instructions: &[Instruction]) -> i64 {
    let mut register = item_number;

    for &instruction in instructions {
        register = perform_instruction(register, instruction);
    }

    register
}

fn perform_instruction(register: i64, instruction: Instruction) -> i64 {
    if let Some(condition) = instruction.condition
        && !does_condition_pass(register, condition)
    {
        return register;
    }

    perform_operation(register, instruction.operation)
}

fn perform_operation(register: i64, operation: Operation) -> i64 {
    match operation {
        Operation::Add { value } => register + value,
        Operation::SubtractFrom { value } => value - register,
    }
}

fn does_condition_pass(register: i64, condition: Condition) -> bool {
    match condition {
        Condition::GreaterThan { value } => register > value,
        Condition::LessThan { value } => register < value,
    }
}

#[cfg(test)]
mod tests {
    use crate::solutions::day11::{Instruction, parse};

    #[test]
    fn perform_instructions() {
        let result = super::perform_instructions(2026, &get_test_instructions());

        assert_eq!(result, 3545);
    }

    fn get_test_instructions() -> Vec<Instruction> {
        parse::parse_instructions(
            "acc = acc + 48 if acc < 460\n\
            acc = 1538 - acc\n\
            acc = 2109 - acc if acc > 1055\n\
            acc = acc + 513\n\
            acc = acc + -8 if acc > 1554\n\
            acc = 3937 - acc\n\
            acc = 4773 - acc if acc > 2385\n\
            acc = acc + 1 if acc > 2380\n\
            acc = 4765 - acc if acc < 2382\n\
            acc = acc + -1 if acc < 2384\n\
            acc = 4769 - acc if acc < 2385\n\
            acc = acc + -359",
        )
        .unwrap()
    }
}
