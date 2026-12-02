use std::{
    cmp::Reverse,
    collections::HashMap,
    fmt::{self, Display},
    num::ParseIntError,
};

pub struct Products {
    pub most_common: u32,
    pub least_common: u32,
}

#[derive(Debug)]
pub enum ComputeError<'a> {
    ParseInt {
        id: &'a str,
        inner_error: ParseIntError,
    },
    LessThanThreeUnique,
}

impl Display for ComputeError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ComputeError::LessThanThreeUnique => write!(f, "require at least three unique IDs"),
            ComputeError::ParseInt { id, inner_error } => {
                write!(f, "could not parse id from \"{}\": {}", id, inner_error)
            }
        }
    }
}

impl std::error::Error for ComputeError<'_> {}

#[derive(Clone, Copy)]
struct IdCount<'a> {
    id: &'a str,
    count: u32,
}

pub fn compute_products<'a>(
    ids: impl IntoIterator<Item = &'a str>,
) -> Result<Products, ComputeError<'a>> {
    let mut id_counts: HashMap<&str, u32> = HashMap::new();

    for id in ids.into_iter() {
        *id_counts.entry(id).or_default() += 1;
    }

    let id_count = id_counts.len();

    if id_count < 3 {
        return Err(ComputeError::LessThanThreeUnique);
    }

    let mut ids_and_counts: Vec<_> = id_counts
        .into_iter()
        .map(|(id, count)| IdCount { id, count })
        .collect();

    ids_and_counts.sort_unstable_by_key(|&id_count| Reverse(id_count.count));

    let most_common = id_product(&[
        ids_and_counts[0].id,
        ids_and_counts[1].id,
        ids_and_counts[2].id,
    ])?;

    let least_common = id_product(&[
        ids_and_counts[id_count - 1].id,
        ids_and_counts[id_count - 2].id,
        ids_and_counts[id_count - 3].id,
    ])?;

    Ok(Products {
        most_common,
        least_common,
    })
}

fn id_product<'a>(ids: &[&'a str]) -> Result<u32, ComputeError<'a>> {
    ids.iter()
        .map(|id| {
            id.parse::<u32>().map_err(|e| ComputeError::ParseInt {
                id: id,
                inner_error: e,
            })
        })
        .product::<Result<u32, _>>()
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
