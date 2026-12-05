/// Advent of Code 2026 — Day 2 (Part 1)
use std::sync::LazyLock;

/// Collect the input program into a LazyLock'd vector of enums
static PROGRAM: LazyLock<Vec<Waypoint>> = LazyLock::new(|| {
    include_str!("../rearranged_program.txt")
        .chars()
        .into_iter()
        .map(|c| match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("error: character in program is not known"),
        })
        .collect()
});

/// Enum representation of waypoints in input program
#[derive(Clone, Copy, PartialEq, Debug)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

const WAYPOINT_COUNT: usize = 6;

impl Waypoint {
    fn sequence_idx(&self) -> usize {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }
}

fn forward_distance(source: &Waypoint, destination: &Waypoint) -> usize {
    let source_idx = source.sequence_idx();
    let destination_idx = destination.sequence_idx();

    if destination_idx > source_idx {
        destination_idx - source_idx
    } else {
        WAYPOINT_COUNT - (source_idx - destination_idx)
    }
}

fn compute_distance(program: &[Waypoint]) -> usize {
    let mut total_distance = 0;
    let mut current = Waypoint::Red;
    for (index, destination) in program.iter().enumerate() {
        let single_distance = forward_distance(&current, destination);
        total_distance += single_distance;

        println!(
            "Iteration {}: {:?} -> {:?}, iteration distance: {}, total distance: {}",
            index, current, destination, single_distance, total_distance
        );
        current = *destination;
    }

    total_distance
}

fn main() {
    LazyLock::force(&PROGRAM);

    println!("Total distance traveled: {}", compute_distance(&PROGRAM))
}

#[cfg(test)]
mod tests {
    use super::{Waypoint, compute_distance, forward_distance};

    #[test]
    fn distance_wraps_forward_and_counts_repeated_waypoint_as_a_full_lap() {
        assert_eq!(forward_distance(&Waypoint::Green, &Waypoint::Red), 3);
        assert_eq!(forward_distance(&Waypoint::Green, &Waypoint::Green), 6);
    }

    #[test]
    fn computation_includes_travel_from_initial_red() {
        assert_eq!(compute_distance(&[Waypoint::Orange]), 1);
    }

    #[test]
    fn descending_color_blocks_reach_the_maximum_distance() {
        let program = [
            Waypoint::Red,
            Waypoint::Violet,
            Waypoint::Blue,
            Waypoint::Green,
            Waypoint::Yellow,
            Waypoint::Orange,
        ];
        assert_eq!(compute_distance(&program), 31);
    }
}
