use std::collections::{HashMap, HashSet, VecDeque};

pub fn find_center_light<'a, 'b>(
    connections: &'a HashMap<&'b str, HashSet<&'b str>>,
) -> Option<&'b str> {
    let mut edge_distances: HashMap<&str, u32> = HashMap::new();

    let mut to_visit = VecDeque::new();

    for (edge_light, _) in connections.iter().filter(|(_, targets)| targets.len() < 4) {
        edge_distances.insert(*edge_light, 0);
        to_visit.push_back(edge_light);
    }

    while let Some(next_light) = to_visit.pop_front() {
        let Some(&edge_distance) = edge_distances.get(next_light) else {
            continue;
        };

        let Some(targets) = connections.get(next_light) else {
            continue;
        };

        for target in targets {
            if edge_distances.contains_key(target) {
                continue;
            }

            edge_distances.insert(target, edge_distance + 1);
            to_visit.push_back(target);
        }
    }

    edge_distances
        .iter()
        .max_by_key(|&(_, edge_distance)| edge_distance)
        .map(|(light, _)| *light)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_center_light() {
        let connections: HashMap<&str, HashSet<&str>> = vec![
            ("4", vec!["9", "1"]),
            ("9", vec!["4", "2", "6"]),
            ("2", vec!["9", "5"]),
            ("1", vec!["4", "6", "3"]),
            ("6", vec!["9", "1", "5", "8"]),
            ("5", vec!["2", "6", "7"]),
            ("3", vec!["1", "8"]),
            ("8", vec!["6", "3", "7"]),
            ("7", vec!["5", "8"]),
        ]
        .iter()
        .map(|(source, targets)| (*source, targets.iter().copied().collect()))
        .collect();

        let result = super::find_center_light(&connections).unwrap();

        assert_eq!(result, "6");
    }
}
