#[path = "../utils.rs"]
mod utils;

use std::collections::HashMap;

fn main() {
    let mut value_counts: HashMap<i64, i64> = HashMap::new();

    if let Ok(lines) = utils::read_lines("../../data/inputs/day01.txt") {
        for line in lines {
            let row_value: i64 = line.unwrap().parse().unwrap();
            value_counts
                .entry(row_value)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }
    }

    let mut key_value_pairs: Vec<_> = value_counts.iter().collect();
    key_value_pairs.sort_by(|a, b| b.1.cmp(a.1));

    let answer_p1: i64 = key_value_pairs.iter().take(3).map(|(k, _)| *k).product();
    let answer_p2: i64 = key_value_pairs
        .iter()
        .rev()
        .take(3)
        .map(|(k, _)| *k)
        .product();

    println!("Product of the three most common IDs is: {}", answer_p1);
    println!("Product of the three least common IDs is: {}", answer_p2);
}
