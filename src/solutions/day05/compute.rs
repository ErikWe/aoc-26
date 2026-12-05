use std::collections::HashSet;

use itertools::Itertools;

use crate::solutions::day05::Button;

pub fn sum_up_to_n_button_presses(buttons: &[Button], n: usize) -> u32 {
    (0..=n)
        .flat_map(|n| n_button_presses(buttons, n))
        .unique()
        .sum()
}

pub fn sum_all_possible_numbers(buttons: &[Button]) -> u32 {
    let mut search = Search {
        buttons,
        discovered: HashSet::new(),
        sum: 0,
    };

    search.explore(0);

    search.sum
}

fn n_button_presses(buttons: &[Button], n: usize) -> impl Iterator<Item = u32> {
    std::iter::repeat_n(buttons.iter().copied(), n)
        .multi_cartesian_product()
        .map(|button_presses| apply_buttons(&button_presses))
}

fn apply_buttons(buttons: &[Button]) -> u32 {
    let mut number = 0;

    for &button_press in buttons {
        number = apply_button(number, button_press);
    }

    number
}

fn apply_button(number: u32, button: Button) -> u32 {
    match button {
        Button::Append { value } => number * 10 + value,
        Button::Multiply { value } => number * value,
        Button::Divide { value } => number / value,
        Button::Replace { key, value } => replace(number, key, value),
        Button::Octal => as_octal(number),
        Button::Remove => number / 10,
    }
}

fn replace(number: u32, key: u32, value: u32) -> u32 {
    number
        .to_string()
        .replace(&key.to_string(), &value.to_string())
        .parse()
        .expect("replacing with numbers results in a number")
}

fn as_octal(number: u32) -> u32 {
    format!("{number:o}")
        .parse()
        .expect("octal number is a decimal number")
}

struct Search<'a> {
    buttons: &'a [Button],
    discovered: HashSet<u32>,
    sum: u32,
}

impl<'a> Search<'a> {
    fn explore(&mut self, number: u32) {
        if number > 9999 || !self.discovered.insert(number) {
            return;
        }

        self.sum += number;

        for &button in self.buttons {
            self.explore(apply_button(number, button));
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(vec![Button::Append { value: 9 }, Button::Multiply { value: 9 }, Button::Divide { value: 2 }, Button::Replace { key: 1, value: 9 }, Button::Octal, Button::Remove], 3, 4268)]
    fn sum_up_to_n_button_presses(
        #[case] buttons: Vec<Button>,
        #[case] n: usize,
        #[case] expected: u32,
    ) {
        let result = super::sum_up_to_n_button_presses(&buttons, n);

        assert_eq!(result, expected);
    }

    #[rstest]
    #[case(vec![Button::Append { value: 9 }, Button::Multiply { value: 9 }, Button::Divide { value: 2 }, Button::Replace { key: 1, value: 9 }, Button::Octal, Button::Remove], 35332647)]
    fn sum_all_possible_numbers(#[case] buttons: Vec<Button>, #[case] expected: u32) {
        let result = super::sum_all_possible_numbers(&buttons);

        assert_eq!(result, expected);
    }

    #[rstest]
    #[case(vec![Button::Append { value: 9 }, Button::Octal, Button::Remove], 1)]
    #[case(vec![Button::Append { value: 9 }, Button::Divide { value: 2 }, Button::Divide { value: 2 }], 2)]
    #[case(vec![Button::Append { value: 9 }, Button::Multiply { value: 9 }, Button::Remove], 8)]
    #[case(vec![Button::Append { value: 9 }, Button::Multiply { value: 9 }, Button::Replace { key: 1, value: 9 }], 89)]
    fn apply_buttons(#[case] buttons: Vec<Button>, #[case] expected: u32) {
        let result = super::apply_buttons(&buttons);

        assert_eq!(result, expected);
    }
}
