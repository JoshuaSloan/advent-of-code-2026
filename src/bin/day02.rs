use std::collections::HashMap;
use std::fs;

fn part_one() {
    let order: Vec<char> = "roygbv".chars().collect();
    let len = order.len();
    let mut answer_p1 = 0;

    let instructions = match fs::read_to_string("data/inputs/day02.txt") {
        Ok(value) => value,
        Err(_) => panic!("Error reading from file!"),
    };

    for target in instructions.chars() {
        loop {
            answer_p1 += 1;
            let c = order[answer_p1 % len];
            if c == target {
                break;
            }
        }
    }

    println!("The robot traveled a distance of: {}", answer_p1);
}

fn part_two() {
    let order: Vec<char> = "roygbv".chars().collect();
    let len = order.len();
    let mut idx = 0;
    let mut current_char: char = order[idx];

    let mut character_counts: HashMap<char, i32> = HashMap::new();
    let mut answer_p2 = 0;

    let instructions = match fs::read_to_string("data/inputs/day02.txt") {
        Ok(value) => value,
        Err(_) => panic!("Error reading from file!"),
    };

    for ch in instructions.chars() {
        character_counts
            .entry(ch)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    while !character_counts.contains_key(&current_char) {
        idx += 1;
        current_char = order[idx];
    }

    while !character_counts.is_empty() {
        let count = character_counts.get(&current_char).expect("Invalid key!");
        if *count > 0 {
            answer_p2 += 6;
            if let Some(value) = character_counts.get_mut(&current_char) {
                *value -= 1;
            }
        } else {
            character_counts.remove(&current_char);
            if character_counts.is_empty() {
                continue;
            }

            let mut idx_changes = 1;
            idx = idx.checked_sub(1).unwrap_or(len - 1);
            current_char = order[idx];

            while !character_counts.contains_key(&current_char) {
                idx = idx.checked_sub(1).unwrap_or(len - 1);
                idx_changes += 1;
                current_char = order[idx];
            }

            if let Some(value) = character_counts.get_mut(&current_char) {
                *value -= 1;
            }

            answer_p2 += 6 - idx_changes;
        }
    }

    println!(
        "The farthest distance the robot can travel is: {}",
        answer_p2
    );
}

fn main() {
    part_one();
    part_two();
}
