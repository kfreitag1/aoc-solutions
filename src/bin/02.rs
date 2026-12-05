advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let mut curr: u64 = 0; // starts at r
    let result = input
        .chars()
        .map_while(|char| match char {
            'r' => Some(0),
            'o' => Some(1),
            'y' => Some(2),
            'g' => Some(3),
            'b' => Some(4),
            'v' => Some(5),
            _ => None,
        })
        .fold(0, |dist, next| {
            let next_dist = (5 + next - curr) % 6 + 1;
            curr = next;
            dist + next_dist
        });

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    // starts at a red waypoint so always longest to
    // have all the reds, then violets, blues, greens,
    // ... reverse order of roygbv

    // each duplicate is a dist of 6, except for the
    // transitions. e.g. r -> b is 4

    let mut counts = [0u64; 6];
    counts[0] = 1; // starts on r
    for index in input.chars().map_while(|char| match char {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }) {
        counts[index] += 1;
    }

    // sum of each (bucket - 1) duplicates (worth 6 each)
    let mut non_zero_entries = 0;
    let duplicates = counts
        .iter()
        .filter(|&count| *count > 0)
        .inspect(|_| non_zero_entries += 1)
        .fold(0, |acc, count| acc + (count - 1) * 6);

    // 5 for each transition (# non empty buckets - 1) BUT
    // -1 for each skip where there is a non-leading 0 in the [1..6]
    // range (i.e. r1 o0 y1 g0 b0 v2) has 2 "skips": g0 b0
    let num_skips = counts
        .iter()
        .skip(1)
        .skip_while(|&x| *x == 0)
        .filter(|&x| *x == 0)
        .fold(0, |acc, _| acc + 1);

    Some(duplicates + (non_zero_entries - 1) * 5 - num_skips)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(103));
    }
}
