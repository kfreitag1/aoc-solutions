use itertools::Itertools;
use nalgebra::{Matrix2, Vector2};
use regex::regex;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

advent_of_code::solution!(6);

struct Grid<T> {
    rows: Vec<Vec<T>>,
    index_map: HashMap<T, (i32, i32)>,
}

impl<T: Default + Copy + Hash + Eq> Grid<T> {
    fn new(length: usize) -> Self {
        Grid {
            rows: {
                std::iter::repeat_with(|| vec![T::default(); length])
                    .take(length)
                    .collect()
            },
            index_map: HashMap::new(),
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

    fn insert(&mut self, row: i32, col: i32, val: T) -> bool {
        let Some(cell) = self.at(row, col) else {
            return false;
        };
        *cell = val;
        self.index_map.insert(val, (row, col)).is_some()
    }

    fn index_of(&self, val: &T) -> Option<(i32, i32)> {
        self.index_map.get(val).copied()
    }

    fn has(&self, val: &T) -> bool {
        self.index_map.contains_key(val)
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

pub fn part_two(input: &str) -> Option<u64> {
    let map = build_bidirectional_map(input);

    let num_total = map.len();
    let side = num_total.isqrt() as i32;
    let mut grid = Grid::<u64>::new(side as usize);

    let random_corner = *map.iter().find(|&(_, set)| set.len() == 2).unwrap().0;
    grid.insert(0, 0, random_corner);

    for (row, col) in (0..side).cartesian_product(0..side) {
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
        // tile (3 neighbours) OR corner for the top and left sides
        .into_iter()
        .find(|id| !grid.has(id) && ((row != 0 && col != 0) || map.get(id).unwrap().len() <= 3))
        .unwrap();

        grid.insert(row, col, id);
    }

    let (x1, y1) = grid.index_of(&1).unwrap(); // map to 47,30
    let (x2, y2) = grid.index_of(&2).unwrap(); // map to 29,59
    let (x3, y3) = grid.index_of(&3).unwrap(); // map to 56,35

    let (xt, yt) = grid.index_of(&2026).unwrap();

    // basis vectors of original
    let v12 = Vector2::new((x2 - x1) as f64, (y2 - y1) as f64);
    let v13 = Vector2::new((x3 - x1) as f64, (y3 - y1) as f64);
    let v1t = Vector2::new((xt - x1) as f64, (yt - y1) as f64);

    // basis vectors in transformed space
    let v1_trans = Vector2::new(29.0 - 47.0, 59.0 - 30.0);
    let v2_trans = Vector2::new(56.0 - 47.0, 35.0 - 30.0);

    let start_trans = Vector2::new(47.0, 30.0);

    let og_matrix = Matrix2::from_columns(&[v12, v13]);
    let thing = og_matrix.lu().solve(&v1t).unwrap();

    let solution = start_trans + thing.x * v1_trans + thing.y * v2_trans;

    println!("{},{}", solution.x.round(), solution.y.round() as u64);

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
