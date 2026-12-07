pub fn compute_distance<'a>(
    waypoint_indices: impl IntoIterator<Item = &'a u32>,
    waypoint_count: u32,
) -> u32 {
    if waypoint_count == 0 {
        return 0;
    }

    let mut distance = 0u32;
    let mut position_index = 0;

    for &waypoint_index in waypoint_indices {
        if waypoint_index > position_index {
            distance += waypoint_index - position_index;
        } else {
            distance += waypoint_count - position_index + waypoint_index;
        }

        position_index = distance % waypoint_count;
    }

    distance
}

pub fn compute_maximum_distance(waypoint_indices: &[u32], waypoint_count: u32) -> u32 {
    waypoint_indices.len() as u32 * waypoint_count
        - (waypoint_count
            - waypoint_indices
                .iter()
                .filter(|&&waypoint_index| waypoint_index != 0)
                .min()
                .unwrap_or(&0))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(vec![1, 4, 4, 5, 4], 16)]
    fn compute_distance(#[case] waypoint_indices: Vec<u32>, #[case] expected: u32) {
        let result = super::compute_distance(&waypoint_indices, 6);

        assert_eq!(result, expected);
    }

    #[rstest]
    #[case(vec![0, 2, 4, 0, 2, 4], 32)]
    fn compute_maximum_distance(#[case] waypoint_indices: Vec<u32>, #[case] expected: u32) {
        let result = super::compute_maximum_distance(&waypoint_indices, 6);

        assert_eq!(result, expected);
    }
}
