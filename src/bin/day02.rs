use std::fs;

fn main() {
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
