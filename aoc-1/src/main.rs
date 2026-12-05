/// Advent of Code 2026 — Day 1 (Part 1 & Part 2)
use std::{collections::HashMap, sync::LazyLock};

/// Collect the input list into a LazyLock'd vector of u32
static LIST: LazyLock<Vec<u32>> = LazyLock::new(|| {
    include_str!("../list.txt")
        .lines()
        .filter_map(|s| s.parse().ok())
        .collect()
});

fn find_three_common(map: &HashMap<u32, u32>, most: bool) {
    // Utilize iterator folding to get the first, second, and third most/least frequent values
    // of the input list without iterating through the HashMap more than once.
    let mut top_three = Vec::with_capacity(3);

    for entry in map {
        top_three.push(entry);

        top_three.sort_by(|a, b| {
            if most {
                b.1.cmp(a.1)
            } else {
                a.1.cmp(b.1)
            }
        });

        top_three.truncate(3);
    }

    // Unwrap values acquired from iterating through the HashMap.
    // We assume that the values exist for this purpose.
    let first = *top_three[0].0;
    let second = *top_three[1].0;
    let third = *top_three[2].0;

    // Most/least often values
    match most {
        true => println!("most often multiplied: {}", first * second * third),
        false => println!("least often multiplied: {}", first * second * third),
    }
}

fn main() {
    // Force the LazyLock to initialize
    LazyLock::force(&LIST);

    // Create HashMap of most frequent values in input list
    let mut frequency: HashMap<u32, u32> = HashMap::new();
    for &i in LIST.iter() {
        if frequency.contains_key(&i) {
            let key = frequency.get_mut(&i);
            let value = key.unwrap();

            *value += 1;

            continue;
        }

        frequency.insert(i, 1);
    }

    // Don't check for top 3 most frequent values if the frequency HashMap is too short
    if frequency.len() < 3 {
        eprintln!("error: input list is too short to find 3 most frequent values.");
        std::process::exit(1);
    }

    // Find the three most and least common values in the input list
    // and print the multiplied result
    find_three_common(&frequency, true);
    find_three_common(&frequency, false);
}
