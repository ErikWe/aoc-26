pub fn compute_minimum_instructions(barcodes: &str) -> usize {
    barcodes
        .lines()
        .map(compute_shortest_instruction_length)
        .sum()
}

fn compute_shortest_instruction_length(barcode: &str) -> usize {
    'instruction_lengths: for instruction_length in 1..(barcode.len()) {
        let mut instructions: Vec<Option<char>> = vec![None; instruction_length];

        for (char_index, char) in barcode.chars().enumerate() {
            if char == '?' {
                continue;
            }

            let instruction_index = char_index % instruction_length;

            if let Some(instruction) = instructions[instruction_index] {
                if instruction != char {
                    continue 'instruction_lengths;
                }
            } else {
                instructions[instruction_index] = Some(char);
            }
        }

        return instruction_length;
    }

    barcode.len()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[case(
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        16
    )]
    fn compute_shortest_instruction_length(#[case] barcode: &str, #[case] expected: usize) {
        let result = super::compute_shortest_instruction_length(barcode);

        assert_eq!(result, expected);
    }
}
