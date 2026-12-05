use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut map: HashMap<u64, u64> = HashMap::new();
    for str in input.split_whitespace() {
        *map.entry(str.parse().ok()?).or_insert(0) += 1;
    }

    let mut max_heap: BinaryHeap<_> = map.into_iter().map(|(key, val)| (val, key)).collect();

    Some(max_heap.pop()?.1 * max_heap.pop()?.1 * max_heap.pop()?.1)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut map: HashMap<u64, u64> = HashMap::new();
    for str in input.split_whitespace() {
        *map.entry(str.parse().ok()?).or_insert(0) += 1;
    }

    let mut max_heap: BinaryHeap<_> = map
        .into_iter()
        .map(|(key, val)| Reverse((val, key)))
        .collect();

    Some(max_heap.pop()?.0.1 * max_heap.pop()?.0.1 * max_heap.pop()?.0.1)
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
