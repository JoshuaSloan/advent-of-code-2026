#[path = "../utils.rs"]
mod utils;

use std::fs;

fn length_shortest_repeating_pattern(s: &str) -> usize {
    let len = s.len();
    for n in 1..=len {
        let mut sequence = vec!['_'; n];
        let mut satisfies = true;
        for i in 0..len {
            let ch = s.chars().nth(i).unwrap();
            if ch == '?' {
                continue; //ignore wildcards
            }
            let c = i % n;
            if sequence[c] == '_' {
                sequence[c] = ch; //initialize pattern sequence
            } else if sequence[c] != ch {
                satisfies = false;
                break; //stop once we know it won't work
            }
        }
        if satisfies {
            return n;
        }
    }
    len
}

fn part_one() {
    let mut answer = 0;
    if let Ok(lines) = utils::read_lines("data/inputs/day04.txt") {
        for line in lines {
            let barcode = line.unwrap();
            answer += length_shortest_repeating_pattern(&barcode);
        }
    }
    println!("The total number of required instructions is: {}", answer);
}

fn part_two() {
    let mut barcode = match fs::read_to_string("data/inputs/day04.txt") {
        Ok(value) => value,
        Err(_) => panic!("Error reading from file!"),
    };
    barcode.retain(|c| !c.is_whitespace());
    println!(
        "The total number of required instructions is: {}",
        length_shortest_repeating_pattern(&barcode)
    );
}

fn main() {
    part_one();
    part_two();
}
