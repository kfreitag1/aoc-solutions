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

pub fn part_two(input: &str) -> Option<u64> {
    None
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
