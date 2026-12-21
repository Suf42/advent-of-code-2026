use std::collections::HashSet;

#[derive(Debug, Clone)]
enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}

fn apply_button(val: u64, btn: &Button) -> u64 {
    match btn {
        Button::Append(a) => {
            if val == 0 {
                *a
            } else {
                format!("{}{}", val, a).parse().unwrap()
            }
        }
        Button::Mul(a) => val * a,
        Button::Div(a) => val / a,
        Button::Replace(a, b) => {
            val.to_string().replace(&a.to_string(), &b.to_string()).parse().unwrap()
        }
        Button::Oct => {
            format!("{:o}", val).parse().unwrap()
        }
        Button::Bksp => val / 10,
    }
}

fn reachable_numbers<F>(buttons: &[Button], mut should_visit: F) -> HashSet<u64>
where
    F: FnMut(usize, u64) -> bool,
{
    let mut visited = HashSet::from([0]);
    let mut current_layer = HashSet::from([0]);

    for step in 1.. {
        let mut next_layer = HashSet::new();

        for &val in &current_layer {
            for btn in buttons {
                let nxt = apply_button(val, btn);
                if should_visit(step, nxt) && visited.insert(nxt) {
                    next_layer.insert(nxt);
                }
            }
        }

        if next_layer.is_empty() {
            break;
        }
        current_layer = next_layer;
    }

    visited
}

fn main() {
    let max_presses = 3;
    // let buttons = vec![Button::Append(9), Button::Mul(9), Button::Div(2), Button::Replace(1, 9), Button::Oct, Button::Bksp];
    let buttons = vec![
        Button::Bksp,
        Button::Append(9),
        Button::Oct,
        Button::Mul(6),
        Button::Append(8),
        Button::Div(2),
        Button::Mul(7),
        Button::Replace(1, 9),
        Button::Replace(0, 5),
    ];

    let ans1: u64 = reachable_numbers(&buttons, |step, _| step <= max_presses).iter().sum();
    println!("Part 1: {ans1}");

    let ans2: u64 = reachable_numbers(&buttons, |_, val| val < 10_000).iter().sum();
    println!("Part 1: {ans2}");
}
