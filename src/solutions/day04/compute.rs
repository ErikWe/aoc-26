pub fn sum_shortest_instruction_lengths<'a>(barcodes: impl IntoIterator<Item = &'a str>) -> usize {
    barcodes
        .into_iter()
        .map(compute_shortest_instruction_length)
        .sum()
}

pub fn compute_shortest_instruction_length(barcode: &str) -> usize {
    for instruction_length in 1..(barcode.len()) {
        let mut instructions: Vec<Option<char>> = vec![None; instruction_length];

        if barcode
            .chars()
            .enumerate()
            .filter(|&(_, color)| color != '?')
            .all(|(index, color)| {
                *instructions[index % instruction_length].get_or_insert(color) == color
            })
        {
            return instruction_length;
        }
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
