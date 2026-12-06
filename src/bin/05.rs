advent_of_code::solution!(5);

use std::collections::HashSet;

use regex::{Regex, regex};

#[derive(Debug)]
enum Button {
    Num(u64),
    Mult(u64),
    Div(u64),
    Swap(u64, u64), // assume only single digit here?
    Oct,
    Bksp,
}

fn apply_button(state: u64, button: &Button) -> u64 {
    match button {
        Button::Num(n) => match state {
            0 => *n,
            _ => (state.to_string() + n.to_string().as_str())
                .parse()
                .unwrap(),
        },
        Button::Mult(n) => state * n,
        Button::Div(n) => state / n,
        Button::Bksp => {
            let state_str = state.to_string();
            state_str[..state_str.len() - 1].parse().unwrap_or(0)
        }
        Button::Oct => format!("{state:o}").parse().unwrap(),
        Button::Swap(n, m) => Regex::new(n.to_string().as_str())
            .unwrap()
            .replace_all(state.to_string().as_str(), m.to_string())
            .to_string()
            .parse()
            .unwrap(),
    }
}

fn apply_button_max_4_digits(state: u64, button: &Button) -> Option<u64> {
    let new_state = apply_button(state, button);

    if new_state.to_string().len() > 4 {
        None
    } else {
        Some(new_state)
    }
}

fn eligble_buttons<'a>(state: u64, all_buttons: &'a [Button]) -> Vec<&'a Button> {
    all_buttons
        .iter()
        .filter(|button| match button {
            Button::Num(_) => true,
            Button::Mult(_) | Button::Div(_) | Button::Oct | Button::Bksp => state > 0,
            Button::Swap(a, _) => state.to_string().contains(a.to_string().as_str()),
        })
        .collect()
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|str| {
            if regex!(r"\[oct\]").is_match(str) {
                Button::Oct
            } else if regex!(r"\[bksp\]").is_match(str) {
                Button::Bksp
            } else if let Some(caps) = regex!(r"\[([0-9]+)\]").captures(str) {
                Button::Num(caps.get(1).unwrap().as_str().parse().unwrap())
            } else if let Some(caps) = regex!(r"\[\*([0-9]+)\]").captures(str) {
                Button::Mult(caps.get(1).unwrap().as_str().parse().unwrap())
            } else if let Some(caps) = regex!(r"\[/([0-9]+)\]").captures(str) {
                Button::Div(caps.get(1).unwrap().as_str().parse().unwrap())
            } else if let Some(caps) = regex!(r"\[([0-9]+)->([0-9]+)\]").captures(str) {
                Button::Swap(
                    caps.get(1).unwrap().as_str().parse().unwrap(),
                    caps.get(2).unwrap().as_str().parse().unwrap(),
                )
            } else {
                unreachable!()
            }
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);
    let mut distinct_numbers = HashSet::<u64>::new();

    // dfs through possible states, could PROLLY make this more efficient
    // with bfs and avoiding paths where we see an existing distinct number
    // since we know that was obtained in equal to or fewer numbers of states
    fn search(
        state: u64,
        depth_remaining: i32,
        next_button: &Button,
        distinct_numbers: &mut HashSet<u64>,
        all_buttons: &[Button],
    ) {
        if depth_remaining == 0 {
            return;
        }

        let new_state = apply_button(state, next_button);
        distinct_numbers.insert(new_state);

        for button in eligble_buttons(new_state, all_buttons) {
            search(
                new_state,
                depth_remaining - 1,
                button,
                distinct_numbers,
                all_buttons,
            );
        }
    }

    for button in eligble_buttons(0, &buttons) {
        search(0, 3, button, &mut distinct_numbers, buttons.as_slice());
    }

    Some(distinct_numbers.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);
    let mut distinct_numbers = HashSet::<u64>::new();

    fn search(
        state: u64,
        next_button: &Button,
        distinct_numbers: &mut HashSet<u64>,
        all_buttons: &[Button],
    ) {
        let Some(new_state) = apply_button_max_4_digits(state, next_button) else {
            return;
        };

        if distinct_numbers.contains(&new_state) {
            return;
        }

        distinct_numbers.insert(new_state);

        for button in eligble_buttons(new_state, all_buttons) {
            search(new_state, button, distinct_numbers, all_buttons);
        }
    }

    for button in eligble_buttons(0, &buttons) {
        search(0, button, &mut distinct_numbers, buttons.as_slice());
    }

    Some(distinct_numbers.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
