use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("inputs/day01.txt").expect("Could not open inputs/day01.txt");
    let reader = BufReader::new(file);
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for line in reader.lines() {
        let line = line.unwrap();
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            let id: u64 = trimmed.parse().expect("Not a valid number");
            *counts.entry(id).or_insert(0) += 1;
        }
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));

    let part1: u64 = entries.iter().take(3).map(|(id, _count)| id).product();
    let part2: u64 = entries.iter().rev().take(3).map(|(id, _count)| id).product();

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}
