use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

fn bfs(adj_list: &HashMap<usize, Vec<usize>>, start_node: usize) -> HashMap<usize, usize> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start_node, 0);
    queue.push_back(start_node);

    while let Some(curr_node) = queue.pop_front() {
        let curr_dist = distances[&curr_node];

        if let Some(neighbours) = adj_list.get(&curr_node) {
            for &neighbour in neighbours {
                distances.entry(neighbour).or_insert_with(|| {
                    queue.push_back(neighbour);
                    curr_dist + 1
                });
            }
        }
    }

    distances
}

fn main() {
    let file = File::open("inputs/day06.txt").expect("Could not open inputs/day06.txt");
    let reader = BufReader::new(file);
    let mut adj_list: HashMap<_, Vec<usize>> = HashMap::new();

    for line in reader.lines() {
        let line = line.unwrap();
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            if let Some((source_node, destination_nodes)) = trimmed.split_once('-') {
                let source_node : usize = source_node.parse().expect("Couldn't parse source_node");

                for neighbour_node in destination_nodes.split(',') {
                    let neighbour_node: usize = neighbour_node.parse().expect("Couldn't parse neighbour_node");
                
                    adj_list.entry(source_node).or_default().push(neighbour_node);
                    adj_list.entry(neighbour_node).or_default().push(source_node);
                }
            }
        }
    }

    // Part 1
    let num_nodes = adj_list.len();
    let grid_width = (num_nodes as f64).sqrt() as usize;
    let target_dist = grid_width - 1; 
    
    
    let corner_distances: HashMap<_, _> = adj_list
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&corner, _)| (corner, bfs(&adj_list, corner)))
        .collect();
    
    let centre = adj_list
        .keys()
        .copied()
        .find(|node| {
            corner_distances.values().all(|dists| dists.get(node) == Some(&target_dist))
        })
        .unwrap();

    println!("Part 1: {centre}");

    // Part 2
    let mut corners = corner_distances.keys().copied();
    let c0 = corners.next().unwrap();
    let c1 = corners
        .find(|&c| corner_distances[&c0][&c] == target_dist)
        .unwrap();

    let temp_coords = |node: usize| -> (usize, usize) {
        let d0 = corner_distances[&c0][&node];
        let d1 = corner_distances[&c1][&node];
        // By assigning c0 = (0, 0) and c1 = (0, target_dist), we can derive simple formulae for any node's position in the temporary coordinate system
        let c = (d0 + target_dist - d1) / 2;
        let r = d0 - c;
        (r, c)
    };

    let transform = |(r, c): (usize, usize), sym: usize| -> (usize, usize) {
        // There are 4 ways to choose c0, and 2 ways to flip c0 and c1 for each choice of c0
        // Luckily, target_dist doubly serves as the length of a side as well as distance from a corner to the middle
        match sym {
            0 => (r, c),
            1 => (c, target_dist - r),
            2 => (target_dist - r, target_dist - c),
            3 => (target_dist - c, r),
            4 => (r, target_dist - c),
            5 => (target_dist - c, target_dist - r),
            6 => (target_dist - r, c),
            7 => (c, r),
            _ => unreachable!(),
        }
    };

    let t1 = temp_coords(1);
    let t2 = temp_coords(2);
    let t3 = temp_coords(3);
    let t2026 = temp_coords(2026);

    for sym in 0..8 {
        let (x1, y1) = transform(t1, sym);
        let (x2, y2) = transform(t2, sym);
        let (x3, y3) = transform(t3, sym);

        // We cannot assume that the grid starts at (0,0), so we offset it by what we know of the current coordinate system using node 1 as the baseline
        let dx = 47isize - x1 as isize;
        let dy = 30isize - y1 as isize;

        if x2 as isize + dx == 29
            && y2 as isize + dy == 59
            && x3 as isize + dx == 56
            && y3 as isize + dy == 35
        {
            let (x2026, y2026) = transform(t2026, sym);
            println!("Part 2: {},{}", x2026 as isize + dx, y2026 as isize + dy);
        }
    }
}
