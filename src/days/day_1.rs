use std::{collections::HashMap, hash::Hash};

use crate::aoc::Part;

pub fn day_1(input: &str, part: Part) -> Result<String, String> {
    let ids: Vec<u32> = parse_ids(input)?;
    
    let ids_to_counts = count_occurrences(&ids);
    let mut ids_sorted_by_frequency = ids_to_counts
        .into_iter()
        .collect::<Vec<_>>();
    ids_sorted_by_frequency.sort_by_key(|(_, freq)| *freq);

    let mut relevant_elements: Vec<(u32, u32)> = vec![];
    match part {
        Part::PartOne => {
            relevant_elements = ids_sorted_by_frequency[
                ids_sorted_by_frequency.len() - 3
                ..=
                ids_sorted_by_frequency.len() - 1
            ].to_vec();
        }

        Part::PartTwo => {
            relevant_elements = ids_sorted_by_frequency[0..=2].to_vec();
        }
    }

    let product: u32 = relevant_elements.into_iter()
        .map(|(id, _)| id)
        .product();

    Ok(product.to_string())
}

fn parse_ids(input: &str) -> Result<Vec<u32>, String> {
    input
        .lines()
        .map(|l| l.parse())
        .collect::<Result<_, _>>()
        .map_err(|_| "non-integer ID".to_owned())
}

fn count_occurrences<H: Hash + Eq + Copy>(input: &[H]) -> HashMap<H, u32> {
    let mut items_to_counts = HashMap::new();
    for i in input {
        let count = items_to_counts.entry(*i).or_insert(0u32);
        *count += 1;
    }

    items_to_counts
}
