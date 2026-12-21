use std::fs::File;
use std::io::{BufRead, BufReader};

fn is_valid_instruction(instruction_length: usize, barcode: &[u8]) -> bool {
    let mut instructions= vec![None; instruction_length];

    for chunk in barcode.chunks(instruction_length) {
        for (instruction, &byte) in instructions.iter_mut().zip(chunk) {
            if byte == b'?' {
                continue;
            }

            if instruction.is_some_and(|colour| colour != byte) {
                return false;
            }

            *instruction = Some(byte);
        }
    }

    true
}

fn main() {
    let mut ans1 = 0;
    let mut full_barcode = String::new();

    let file = File::open("inputs/day04.txt").expect("Could not open inputs/day04.txt");
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.unwrap();
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            full_barcode.push_str(trimmed);

            let barcode = trimmed;
            let barcode_length = barcode.len();
            for instruction_length in 1..=barcode_length {
                if is_valid_instruction(instruction_length, barcode.as_bytes()) {
                    ans1 += instruction_length;
                    break;
                }
            }
        }
    }

    println!("Part 1: {ans1}");

    let n = full_barcode.len();
    let mut ans2 = n;

    let coloured_indices: Vec<_> = full_barcode
        .as_bytes()
        .iter()
        .enumerate()
        .filter_map(|(i, &b)| (b != b'?').then_some((i, b)))
        .collect();

    let mut bad_lengths = vec![false; n + 1]; // mark impossible instruction_lengths as true

    for (idx, &(i, c1)) in coloured_indices.iter().enumerate() {
        for &(j, c2) in &coloured_indices[idx + 1..] {
            if c1 != c2 {
                bad_lengths[j - i] = true;
            }
        }
    }

    for len in 1..=n {
    if !(len..=n).step_by(len).any(|mult| bad_lengths[mult]) {
        ans2 = len;
        break;
    }
}

    println!("Part 2: {ans2}");
}
