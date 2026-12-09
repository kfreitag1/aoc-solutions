use std::cmp::min;

use regex::regex;

advent_of_code::solution!(8);

#[derive(Debug)]
struct Input<'a> {
    seed: &'a [u8],
    start: usize,
    length: usize,
}

fn parse_input<'a>(input: &'a str) -> Input<'a> {
    let Some(caps) = regex!(r".+: ([[:alpha:]]+)\n.+: (\d+)\n.+: (\d+)").captures(input) else {
        panic!("invalid input")
    };

    Input {
        seed: caps.get(1).unwrap().as_str().as_bytes(),
        start: caps.get(2).unwrap().as_str().parse().unwrap(),
        length: caps.get(3).unwrap().as_str().parse().unwrap(),
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let input = parse_input(input);

    let buffer_length = input.start + input.length - 1;
    let mut buffer = Vec::with_capacity(buffer_length);
    buffer.extend_from_slice(input.seed);

    let mut step = 1;

    while buffer.len() < buffer_length {
        let target_len = min(step, buffer_length - buffer.len());
        let input_range = (step * 2 - 1 - target_len)..(step * 2 - 1);

        buffer.extend_from_within(input_range);
        let new_len = buffer.len();
        buffer[new_len - target_len..].reverse();

        step += 1;
    }

    String::from_utf8(buffer[(input.start - 1)..buffer_length].to_vec()).ok()
}

pub fn part_two(input: &str) -> Option<String> {
    let input = parse_input(input);
    let start = input.start + 100000000000000;

    // get the number of steps required
    let total_num_needed = start + input.length - 1;
    let cum_positive_int_sum = total_num_needed - input.seed.len();
    // rearranging series formula S = n(n + 1)/2 => n = (sqrt(8S + 1) - 1)/2
    let last_needed_step =
        (((8.0 * cum_positive_int_sum as f64 + 1.0).sqrt() - 1.0) / 2.0).ceil() as usize;

    // only need enough buffer long enough to do the input for the last step
    let buffer_length = 2 * last_needed_step - 1; // assume this is less than seed
    let mut buffer = Vec::with_capacity(buffer_length);
    buffer.extend_from_slice(input.seed);

    // forward pass: build buffer of size O(sqrt(start))
    let mut step = 0;
    while buffer.len() < buffer_length {
        step += 1;

        let target_len = min(step, buffer_length - buffer.len());
        let input_range = (step * 2 - 1 - target_len)..(step * 2 - 1);

        buffer.extend_from_within(input_range);
        let new_len = buffer.len();
        buffer[new_len - target_len..].reverse();
    }

    // backwards pass: build password from end of buffer
    let mut password = vec![0u8; input.length];
    let mut curr_index = input.length as i32 - 1;
    let skip_from_last_step_needed =
        last_needed_step + input.seed.len() + (last_needed_step + 1) * last_needed_step / 2
            - total_num_needed
            - 1;

    let mut step = last_needed_step;
    let mut range = (step - 1)..(step * 2 - 1);
    let mut range_index = skip_from_last_step_needed;

    // build password from back to front
    while curr_index >= 0 {
        // done the current chunk so need to go down one
        if !range.contains(&range_index) {
            step -= 1;
            range = (step - 1)..(step * 2 - 1);
            range_index = step - 1;
        }

        password[curr_index as usize] = buffer[range_index];
        range_index += 1;
        curr_index -= 1;
    }

    String::from_utf8(password.to_vec()).ok()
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
