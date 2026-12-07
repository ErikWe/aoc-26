use std::{
    fmt::{self, Display},
    num::ParseIntError,
};

use itertools::Itertools;

pub struct Products {
    pub most_common: u64,
    pub least_common: u64,
}

#[derive(Debug)]
pub enum ComputeError<'a> {
    ParseId {
        id: &'a str,
        inner_error: ParseIntError,
    },
    LessThanThreeUnique,
}

impl Display for ComputeError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComputeError::LessThanThreeUnique => write!(f, "at least three unique IDs is required"),
            ComputeError::ParseId { id, inner_error } => {
                write!(f, "could not parse id \"{id}\" as number: {inner_error}")
            }
        }
    }
}

impl std::error::Error for ComputeError<'_> {}

#[derive(Clone, Copy)]
struct IdCount<'a> {
    id: &'a str,
    count: usize,
}

pub fn compute_products<'a>(
    ids: impl IntoIterator<Item = &'a str>,
) -> Result<Products, ComputeError<'a>> {
    let id_counts = ids.into_iter().counts();

    let id_count = id_counts.len();

    if id_count < 3 {
        return Err(ComputeError::LessThanThreeUnique);
    }

    let mut ids_and_counts: Vec<_> = id_counts
        .into_iter()
        .map(|(id, count)| IdCount { id, count })
        .collect();

    ids_and_counts.sort_unstable_by_key(|&id_count| id_count.count);

    let most_common = id_product(&[
        ids_and_counts[id_count - 1].id,
        ids_and_counts[id_count - 2].id,
        ids_and_counts[id_count - 3].id,
    ])?;

    let least_common = id_product(&[
        ids_and_counts[0].id,
        ids_and_counts[1].id,
        ids_and_counts[2].id,
    ])?;

    Ok(Products {
        most_common,
        least_common,
    })
}

fn id_product<'a>(ids: &[&'a str]) -> Result<u64, ComputeError<'a>> {
    ids.iter()
        .map(|id| {
            id.parse::<u64>()
                .map_err(|e| ComputeError::ParseId { id, inner_error: e })
        })
        .product::<Result<u64, _>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_common() {
        let result = compute_products(get_test_ids()).unwrap().most_common;

        assert_eq!(186276, result);
    }

    #[test]
    fn least_common() {
        let result = compute_products(get_test_ids()).unwrap().least_common;

        assert_eq!(193050, result);
    }

    fn get_test_ids() -> Vec<&'static str> {
        vec![
            "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78",
            "57", "45", "57", "76", "43", "43", "76",
        ]
    }
}
