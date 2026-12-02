use std::io;

fn color_to_idx(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid input <{:?}>", c),
    }
}

// Distances from -> to.
// The matrix is very easy to fill by hand. Take as example the very first
// column - spot the pattern.
const MATRIX: [[usize; 6]; 6] = [
    // r, o, y, g, b, v
    [6, 1, 2, 3, 4, 5], // r
    [5, 6, 1, 2, 3, 4], // o
    [4, 5, 6, 1, 2, 3], // y
    [3, 4, 5, 6, 1, 2], // g
    [2, 3, 4, 5, 6, 1], // b
    [1, 2, 3, 4, 5, 6], // v
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let mut result = 0;
    let mut current = color_to_idx('r');

    for next in input.trim().chars() {
        let next = color_to_idx(next);
        result += MATRIX[current][next];
        current = next;
    }

    println!("{}", result);

    // Second part of the puzzle.

    let mut input = Vec::from_iter(input.trim().chars().map(|c| color_to_idx(c)));

    current = color_to_idx('r');
    result = 0;

    while !input.is_empty() {
        let mut candidates: Vec<_> = MATRIX[current].iter().copied().enumerate().collect();
        candidates.sort_by_key(|(_, distance)| *distance);

        for (next_idx, distance) in candidates.iter().rev() {
            if let Some(idx) = input.iter().position(|i| *i == *next_idx) {
                input.swap_remove(idx);
                result += distance;
                current = *next_idx;
                break;
            }
        }
    }

    println!("{}", result);

    Ok(())
}
