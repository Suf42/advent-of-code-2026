use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("inputs/day03.txt").expect("Could not open inputs/day03.txt");
    let reader = BufReader::new(file);
    let grid: Vec<Vec<_>> = reader
        .lines()
        .filter_map(|line| {
            let line = line.unwrap();
            let trimmed = line.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.chars().collect())
            }
        })
        .collect();
    
    let n = grid.len();
    let mut ans = 0;

    for square_size in 2..=n {
        for row_window in grid.windows(square_size) {
            let top = &row_window[0];
            let bottom = &row_window[square_size - 1];

            for j in 0..=top.len().saturating_sub(square_size) {
                if top[j] == '#'
                    && top[j + square_size - 1] == '#'
                    && bottom[j] == '#'
                    && bottom[j + square_size - 1] == '#'
                {
                    ans += 1;
                }
            }
        }
    }

    println!("Part 1: {ans}");

    let trees: HashSet<(isize, isize)> = grid
    .iter()
    .enumerate()
    .flat_map(|(r, row)| {
        row.iter().enumerate().filter_map(move |(c, &ch)| {
            if ch == '#' {
                Some((r as isize, c as isize))
            } else {
                None
            }
        })
    })
    .collect();

    let mut count = 0;

    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            if (r1, c1) == (r2, c2) {
                continue;
            }

            let dr = r2 - r1;
            let dc = c2 - c1;

            let p3 = (r1 - dc, c1 + dr);
            let p4 = (r2 - dc, c2 + dr);

            if trees.contains(&p3) && trees.contains(&p4) {
                count += 1;
            }
        }
    }

    println!("Part 2: {}", count / 4);
}
