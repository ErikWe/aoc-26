use std::collections::HashSet;

use crate::solutions::day02::WaypointIndex;

pub fn compute_distance<'a>(
    program: impl IntoIterator<Item = &'a WaypointIndex>,
    waypoint_count: u32,
) -> u32 {
    if waypoint_count == 0 {
        return 0;
    }

    let mut distance = 0;
    let mut position = 0;

    for waypoint in program {
        if waypoint.index > position {
            distance += waypoint.index - position;
        } else {
            distance += waypoint_count - position + waypoint.index;
        }

        position = distance % waypoint_count;
    }

    distance
}

pub fn compute_maximum_distance<'a>(program: &[WaypointIndex], waypoint_count: u32) -> u32 {
    let mut visited = HashSet::new();
    let mut lapping_distance = 0;

    for waypoint in program {
        if waypoint.index == 0 || !visited.insert(waypoint.index) {
            lapping_distance += waypoint_count;
        }
    }

    let non_lapping_distance = visited.len() as u32 * waypoint_count
        - (waypoint_count - visited.iter().min().unwrap_or(&0));

    lapping_distance + non_lapping_distance
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::solutions::day02::WaypointIndex;

    #[rstest]
    #[case(vec![1, 4, 4, 5, 4], 16)]
    fn compute_distance(#[case] waypoint_indices: Vec<u32>, #[case] expected: u32) {
        let program: Vec<WaypointIndex> = waypoint_indices
            .into_iter()
            .map(|waypoint_index| WaypointIndex {
                index: waypoint_index,
            })
            .collect();

        let result = super::compute_distance(&program, 6);

        assert_eq!(result, expected);
    }

    #[rstest]
    #[case(vec![0, 2, 4, 0, 2, 4], 32)]
    fn compute_maximum_distance(#[case] waypoint_indices: Vec<u32>, #[case] expected: u32) {
        let program: Vec<WaypointIndex> = waypoint_indices
            .into_iter()
            .map(|waypoint_index| WaypointIndex {
                index: waypoint_index,
            })
            .collect();

        let result = super::compute_maximum_distance(&program, 6);

        assert_eq!(result, expected);
    }
}
