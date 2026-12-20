use std::collections::HashMap;
use std::fs;

const NUM_COLOURS: usize = 6;

fn parse_waypoint(b: u8) -> usize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Unknown waypoint: {}", b as char),
    }
}

fn next_waypoint(distance: usize, colour_index: usize) -> usize {
    let rem = distance % NUM_COLOURS;
    if rem < colour_index {
        distance + (colour_index - rem)
    } else {
        distance + (6 - rem) + colour_index
    }
}

fn take_farthest_waypoint(distance: usize, counts: &mut HashMap<usize, usize>) -> usize {
    let step = (1..=NUM_COLOURS).rev().find_map(|step| {
        let colour_index = (distance + step) % NUM_COLOURS;
        let count = counts.get_mut(&colour_index)?;

        if *count > 0 {
            *count -= 1;
            Some(step)
        } else {
            None
        }
    }).expect("No remaining waypoints in counts");

    distance + step
}

fn main() {
    let contents = fs::read_to_string("inputs/day02.txt")
        .expect("Failed to read inputs/day02.txt");
    let program = contents.trim();
    let waypoints: Vec<_> = program.bytes().map(parse_waypoint).collect();

    let distance1 = waypoints
        .iter()
        .fold(0, |distance, &colour_index| next_waypoint(distance, colour_index));

    println!("Distance (Part 1): {distance1}");

    let mut counts: HashMap<usize, usize> = HashMap::new();
    for &colour_index in &waypoints {
        *counts.entry(colour_index).or_insert(0) += 1;
    }

    let distance2 = (0..waypoints.len()).fold(0, |distance, _| {
        take_farthest_waypoint(distance, &mut counts)
    });

    println!("Distance (Part 2): {distance2}");
}
