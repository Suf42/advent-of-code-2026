use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn parse_coords(s: &str) -> (f64, f64) {
    let (x_str, y_str) = s.split_once(',').expect("Invalid coordinate pair");
    let x: f64 = x_str.parse().expect("Invalid x");
    let y: f64 = y_str.parse().expect("Invalid y");
    (x, y)
}

fn solve_rref(matrix: &mut [Vec<f64>]) -> Vec<Option<f64>> {
    let num_equations = matrix.len();
    let num_vars = matrix[0].len() - 1;
    let mut curr_pivot_row = 0;
    
    for curr_var in 0..num_vars {
        if curr_pivot_row >= num_equations {
            break;
        }

        // Find pivot and swap the rows
        let Some(non_zero_row) = (curr_pivot_row..num_equations).find(|&r| matrix[r][curr_var].abs() > 1e-9) else {
            continue;
        };
        matrix.swap(curr_pivot_row, non_zero_row);

        // Scale pivot to 1
        let pivot_value = matrix[curr_pivot_row][curr_var];
        for c in curr_var..=num_vars {
            matrix[curr_pivot_row][c] /= pivot_value;
        }

        // Eliminate every other row in pivot column to 0
        for r in 0..num_equations {
            if r == curr_pivot_row {
                continue;
            }

            let factor = matrix[r][curr_var];
            for c in curr_var..=num_vars {
                 matrix[r][c] -= factor * matrix[curr_pivot_row][c];
            }
        }

        curr_pivot_row += 1;
    }

    let mut solutions = vec![None; num_vars];
    for r in 0..num_equations {
        let non_zeros: Vec<_> = (0..num_vars)
            .filter(|&c| matrix[r][c].abs() > 1e-9)
            .collect();
        // Free variables are None. We make a bold assumption that SHOVEL will not be a free variable
        if non_zeros.len() == 1 {
            solutions[non_zeros[0]] = Some(matrix[r][num_vars]);
        }
    }
    solutions
}

fn main() {
    let file = File::open("inputs/day07.txt").expect("Could not open inputs/day07.txt");
    let reader = BufReader::new(file);
    
    let mut name_to_id = HashMap::new();
    let mut get_id = |name: &str| -> usize {
        let next_id = name_to_id.len();
        *name_to_id.entry(name.to_string()).or_insert(next_id)
    };

    // Temporary storage for parsed equations: (coeffs: Vec<(var_id, weight)>, rhs_x, rhs_y)
    let mut equations = Vec::new();

    for line in reader.lines() {
        let line = line.unwrap();
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            let tokens: Vec<_> = trimmed.split_whitespace().collect();
            match tokens.as_slice() {
                // Format: "<A> is at <x>,<y>"
                [a, "is", "at", coords] => {
                    let id_a = get_id(a);
                    let (x, y) = parse_coords(coords);
                    equations.push((vec![(id_a, 1.0)], x, y));
                }
                // Format: "<A> is <dx>,<dy> from <B>"
                [a, "is", offset, "from", b] => {
                    let id_a = get_id(a);
                    let id_b = get_id(b);
                    let (dx, dy) = parse_coords(offset);
                    equations.push((vec![(id_a, 1.0), (id_b, -1.0)], dx, dy));
                }
                // Format: "<A> is between <B> and <C>"
                [a, "is", "between", b, "and", c] => {
                    let id_a = get_id(a);
                    let id_b = get_id(b);
                    let id_c = get_id(c);
                    equations.push((vec![(id_a, 2.0), (id_b, -1.0), (id_c, -1.0)], 0.0, 0.0));
                }
                _ => panic!("Unexpected line format: {}", trimmed),
            }
        }
    }

    let num_vars = name_to_id.len();
    let mut mat_x = vec![vec![0.0; num_vars + 1]; equations.len()];
    let mut mat_y = vec![vec![0.0; num_vars + 1]; equations.len()];

    for (row_idx, (terms, rhs_x, rhs_y)) in equations.into_iter().enumerate() {
        for (var_id, weight) in terms {
            mat_x[row_idx][var_id] = weight;
            mat_y[row_idx][var_id] = weight;
        }
        mat_x[row_idx][num_vars] = rhs_x;
        mat_y[row_idx][num_vars] = rhs_y;
    }

    let sol_x = solve_rref(&mut mat_x);
    let sol_y = solve_rref(&mut mat_y);

    if let Some(&shovel_id) = name_to_id.get("SHOVEL") {
        let x = sol_x[shovel_id].expect("SHOVEL x unsolvable").round() as i64;
        let y = sol_y[shovel_id].expect("SHOVEL y unsolvable").round() as i64;
        println!("Part 1 (SHOVEL): {},{}", x, y);
    }

    if let Some(&x_id) = name_to_id.get("X") {
        let x = sol_x[x_id].expect("X x unsolvable").round() as i64;
        let y = sol_y[x_id].expect("X y unsolvable").round() as i64;
        println!("Part 2 (X): {},{}", x, y);
    }
}
