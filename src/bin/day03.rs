#[path = "../utils.rs"]
mod utils;

fn corners_contain_trees(
    grid: &Vec<Vec<char>>,
    x1: usize,
    y1: usize,
    x2: usize,
    y2: usize,
    target: char,
) -> bool {
    let point1 = grid.get(x1).and_then(|row| row.get(y1)); //bottom left
    let point2 = grid.get(x2).and_then(|row| row.get(y2)); //bottom right

    point1 == Some(&target) && point2 == Some(&target)
}

fn part_one() {
    let mut grid: Vec<Vec<char>> = Vec::new();

    if let Ok(lines) = utils::read_lines("data/inputs/day03.txt") {
        for line in lines {
            grid.push(line.unwrap().chars().collect());
        }
    }

    let mut square_count = 0;

    for (x, row) in grid.iter().enumerate() {
        for (y, ch) in row.iter().enumerate() {
            if *ch == '#' {
                for i in y + 1..row.len() {
                    if row[i] == '#' {
                        let side_length = i - y;
                        if corners_contain_trees(&grid, x + side_length, y, x + side_length, i, '#')
                        {
                            square_count += 1;
                        }
                    }
                }
            }
        }
    }

    println!("The number of squares in the grid is: {}", square_count);
}

fn part_two() {
    let mut grid: Vec<Vec<char>> = Vec::new();

    if let Ok(lines) = utils::read_lines("data/inputs/day03.txt") {
        for line in lines {
            grid.push(line.unwrap().chars().collect());
        }
    }

    let mut square_count = 0;

    for (x, row) in grid.iter().enumerate() {
        for (y, ch) in row.iter().enumerate() {
            if *ch == '#' {
                for i in x..grid.len() {
                    for j in y + 1..row.len() {
                        if grid[i][j] == '#' {
                            if i == x {
                                //non-rotated
                                let side_length = j - y;
                                if corners_contain_trees(
                                    &grid,
                                    x + side_length,
                                    y,
                                    x + side_length,
                                    j,
                                    '#',
                                ) {
                                    square_count += 1;
                                }
                            } else {
                                //rotated
                                if y as i32 - (i as i32 - x as i32) < 0
                                    || j as i32 - (i as i32 - x as i32) < 0
                                {
                                    continue; //usize cannot be < 0
                                }

                                if corners_contain_trees(
                                    &grid,
                                    x + (j - y),
                                    y - (i - x),
                                    i + (j - y),
                                    j - (i - x),
                                    '#',
                                ) {
                                    square_count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    println!(
        "The number of rotatable squares in the grid is: {}",
        square_count
    );
}

fn main() {
    part_one();
    part_two();
}
