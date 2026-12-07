use itertools::Itertools;
use regex::regex;
use std::collections::{HashMap, HashSet};

advent_of_code::solution!(6);

struct Grid<T> {
    rows: Vec<Vec<T>>,
}

impl<T: Default + Copy> Grid<T> {
    fn new(length: usize) -> Self {
        Grid {
            rows: {
                std::iter::repeat_with(|| vec![T::default(); length])
                    .take(length)
                    .collect()
            },
        }
    }

    fn at(&mut self, row: i32, col: i32) -> Option<&mut T> {
        let range = 0..self.rows.len() as i32;
        if !range.contains(&row) || !range.contains(&col) {
            return None;
        }
        let row = row as usize;
        let col = col as usize;

        self.rows.get_mut(row).and_then(|row| row.get_mut(col))
    }
}

impl std::fmt::Debug for Grid<u64> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\n")?;
        for row in &self.rows {
            for val in row {
                write!(f, "{:^5}", val.to_string())?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

fn build_bidirectional_map(input: &str) -> HashMap<u64, HashSet<u64>> {
    let mut map = HashMap::<_, HashSet<_>>::new();

    for line in input.split_whitespace() {
        let caps = regex!(r"([0-9]+)-(.+)").captures(line).unwrap();
        let from = caps.get(1).unwrap().as_str().parse().unwrap();
        let to_nums: Vec<_> = caps
            .get(2)
            .unwrap()
            .as_str()
            .split(',')
            .map(|num| num.parse().unwrap())
            .collect();

        for to in to_nums {
            map.entry(from).or_default().insert(to);
            map.entry(to).or_default().insert(from);
        }
    }
    map
}

pub fn part_one(input: &str) -> Option<u64> {
    let map = build_bidirectional_map(input);
    let mut used = HashSet::new();

    let num_total = map.len();
    let side = num_total.isqrt();
    let half_side = (side + 1) / 2; // only need to build a quarter of the square!
    let mut grid = Grid::<u64>::new(half_side);

    let random_corner = *map.iter().find(|&(_, set)| set.len() == 2).unwrap().0;
    *grid.at(0, 0).unwrap() = random_corner;
    used.insert(random_corner);

    let middle = (half_side - 1) as i32;
    for (row, col) in (0..=middle).cartesian_product(0..=middle) {
        if (row, col) == (0, 0) {
            continue;
        }

        // only the (0,1) spot will have two possible choices, otherwise there
        // should ALWAYS just be a single option
        let id: u64 = [
            grid.at(row - 1, col).copied(), // top neighbour
            grid.at(row, col - 1).copied(), // left neighbour
        ]
        .into_iter()
        .flatten()
        .map(|id| map.get(&id).unwrap())
        .cloned()
        .reduce(|acc, set| &acc & &set)
        .unwrap()
        // only consider unseen neighbours, also needs to be an "edge"
        // tile (3 neighbours) for the top and left sides
        .into_iter()
        .find(|id| {
            !used.contains(id) && ((row != 0 && col != 0) || map.get(id).unwrap().len() == 3)
        })
        .unwrap();

        *grid.at(row, col).unwrap() = id;
        used.insert(id);
    }

    Some(*grid.at(middle, middle).unwrap())
}

pub fn part_two(_input: &str) -> Option<u64> {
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
