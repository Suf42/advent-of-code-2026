fn backtrack(seed: &str, index: usize) -> char {
    let mut index = index; // Temporarily work with 1-index for clarity
    let s = seed.len();

    while index > s {
        let t = index - s;

        // Step N appends tN = N(N+1)/2 chars -> t <= N(N+1)/2 can be converted into the quadratic solution
        // n = ceil((sqrt(8t + 1) - 1) / 2)
        // Some tricks we use here for rounding safety
        // 1. ceil(a / 2) = (a + 1) / 2 -> explains the extra + 1 in let n = ...
        // 2. .isqrt() rounds down, so we convert ceil(sqrt(x)) = floor(sqrt(x - 1)) + 1
        let ceil_sqrt = (8 * t).isqrt() + 1;
        let n = (ceil_sqrt - 1 + 1) / 2;

        // Offset in S + tN-1 + 1...S + tN-1 + N
        let offset = t - (n - 1) * n / 2;

        // The appended block S + tN-1 + 1...S + tN-1 + N come from chars N, N + 1, ..., 2N-1
        // When offset = 1, updated index should be 2N-1 (due to reversing)
        // When offset = N, updated index should be N
        // This leaves us with a formula to update index to 2N - offset
        index = 2 * n - offset;
    }

    seed.chars().nth(index - 1).unwrap()
}

fn solve(seed: &str, start: usize, length: usize) -> String {
    (start..start + length)
        .map(|i| backtrack(seed, i))
        .collect()
}

fn main() {
    // let mut seed = String::from("wjckrnfd");
    // let start = 1676;
    // let length = 16;

    // seed.reserve(start + length - seed.len());

    // for n in 1.. {
    //     if seed.len() >= start + length {
    //         break;
    //     }

    //     let start_idx = seed.len();
    //     seed.extend_from_within(n - 1..2 * n - 1);

    //     unsafe {
    //         seed.as_bytes_mut()[start_idx..].reverse();
    //     }
    // }

    // println!("Part 1: {}", &seed[start - 1..start + length - 1]);

    const SEED: &str = "wjckrnfd";
    const START: usize = 1676;
    const LENGTH: usize = 16;
    const PART2_OFFSET: usize = 100_000_000_000_000;

    println!("Part 1: {}", solve(SEED, START, LENGTH));
    println!("Part 2: {}", solve(SEED, START + PART2_OFFSET, LENGTH));
}
