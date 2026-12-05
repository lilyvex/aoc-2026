/// Advent of Code 2026 — Day 3 (Part 1 & Part 2)
use std::{collections::HashSet, sync::LazyLock};

/// Collect the input grid into a LazyLock'd vector of tuple line numbers and bools
static INPUT: LazyLock<Vec<(usize, bool)>> = LazyLock::new(|| {
    let input = include_str!("../input.txt");
    let mut tmp_vec: Vec<(usize, bool)> = vec![];

    for (row, line) in input.lines().enumerate() {
        for c in line.chars() {
            tmp_vec.push((row, c == '#'));
        }
    }

    tmp_vec
});

/// Check for grid-aligned squares
fn find_grid_squares(input: &[(usize, bool)]) -> usize {
    if input.is_empty() {
        return 0;
    }

    let height = input.iter().map(|(row, _)| *row).max().unwrap() + 1;
    let width = input.iter().take_while(|(row, _)| *row == 0).count();

    if height < 2 || width < 2 {
        return 0;
    }

    let mut count = 0;

    for row in 0..height {
        for col in 0..width {
            if !input[row * width + col].1 {
                continue;
            }

            for size in 1..=height.min(width) {
                let bottom = row + size;
                let right = col + size;

                if bottom >= height || right >= width {
                    break;
                }

                if input[row * width + right].1
                    && input[bottom * width + col].1
                    && input[bottom * width + right].1
                {
                    count += 1;
                }
            }
        }
    }

    count
}

// Check for grid-aligned, and rotated squares
fn find_rotated_squares(input: &[(usize, bool)]) -> usize {
    if input.is_empty() {
        return 0;
    }

    let width = input.iter().take_while(|(row, _)| *row == 0).count();
    let trees: HashSet<(isize, isize)> = input
        .iter()
        .enumerate()
        .filter(|(_, (_, tree))| *tree)
        .map(|(i, _)| ((i / width) as isize, (i % width) as isize))
        .collect();

    let mut count = 0;
    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            if (r1, c1) == (r2, c2) {
                continue;
            }

            let dr = r2 - r1;
            let dc = c2 - c1;

            // Rotate 90 degrees.
            let c = (r2 - dc, c2 + dr);
            let d = (r1 - dc, c1 + dr);

            if trees.contains(&c) && trees.contains(&d) {
                count += 1;
            }
        }
    }

    count / 4
}

fn main() {
    let input = LazyLock::force(&INPUT);

    println!("Grid squares only: {}", find_grid_squares(input));
    println!("Grid and rotates squares: {}", find_rotated_squares(input));
}
