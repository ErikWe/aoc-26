use std::{cmp::Reverse, collections::HashMap};

pub struct Products {
    pub most_common: u32,
    pub least_common: u32,
}

#[derive(Clone, Copy)]
struct IdCount {
    id: u32,
    count: u32,
}

pub fn compute_products(ids: &[u32]) -> Option<Products> {
    let mut id_counts: HashMap<u32, u32> = HashMap::new();

    for &id in ids {
        *id_counts.entry(id).or_default() += 1;
    }

    let id_count = id_counts.len();

    if id_count < 3 {
        return None;
    }

    let mut ids_and_counts: Vec<_> = id_counts
        .into_iter()
        .map(|(id, count)| IdCount { id, count })
        .collect();

    ids_and_counts.sort_unstable_by_key(|&id_count| Reverse(id_count.count));

    let most_common = ids_and_counts[0].id * ids_and_counts[1].id * ids_and_counts[2].id;

    let least_common = ids_and_counts[id_count - 1].id
        * ids_and_counts[id_count - 2].id
        * ids_and_counts[id_count - 3].id;

    Some(Products {
        most_common,
        least_common,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_common() {
        let result = compute_products(&get_test_ids()).unwrap().most_common;

        assert_eq!(186276, result);
    }

    #[test]
    fn least_common() {
        let result = compute_products(&get_test_ids()).unwrap().least_common;

        assert_eq!(193050, result);
    }

    fn get_test_ids() -> Vec<u32> {
        vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]
    }
}
