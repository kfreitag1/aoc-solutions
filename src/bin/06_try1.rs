advent_of_code::solution!(6);

use std::{
    collections::{HashMap, HashSet},
    fmt::Debug,
    hash::Hash,
};

use regex::regex;

#[derive(Clone)]
struct SquareGrid<T: Hash + Eq + Default + Copy> {
    rows: Vec<Vec<T>>,
    length: usize,
}

impl<T: Hash + Eq + Default + Copy> SquareGrid<T> {
    fn new(length: usize) -> Self {
        SquareGrid {
            rows: Vec::new(),
            length: length,
        }
    }

    fn at<'a>(&'a self, row: i32, col: i32) -> Option<&'a T> {
        let range = 0..self.length as i32;
        if !range.contains(&row) || !range.contains(&col) {
            return None;
        }
        let row = row as usize;
        let col = col as usize;

        self.rows.get(row).and_then(|row| row.get(col))
    }

    // dumb optimization since we'll be copying around these grids lots, don't
    // want to have a bunch of wasted space just holding None values
    fn at_mut<'a>(&'a mut self, row: i32, col: i32) -> Option<&'a mut T> {
        let range = 0..self.length as i32;
        if !range.contains(&row) || !range.contains(&col) {
            return None;
        }
        let row = row as usize;
        let col = col as usize;

        if self.rows.len() <= row {
            let num_new_rows = self.rows.len() - row + 1;
            self.rows
                .extend(std::iter::repeat_with(|| Vec::new()).take(num_new_rows));
        }
        let row = self.rows.get_mut(row).unwrap();

        if row.len() <= col {
            let num_new_cols = row.len() - col + 1;
            row.extend(std::iter::repeat_with(|| T::default()).take(num_new_cols));
        }
        row.get_mut(col)
    }
}

impl Debug for SquareGrid<Option<u64>> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.rows {
            for val in row {
                write!(
                    f,
                    "{:^5}",
                    val.map(|x| x.to_string()).unwrap_or("/".to_string())
                )?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

fn build_bidirectional_map(input: &str) -> (HashMap<u64, HashSet<u64>>, HashSet<u64>) {
    let mut map = HashMap::<_, HashSet<_>>::new();
    let mut unique = HashSet::new();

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

        unique.insert(from);
        unique.extend(&to_nums);

        for to in to_nums {
            map.entry(from).or_default().insert(to);
            map.entry(to).or_default().insert(from);
        }
    }
    (map, unique)
}

fn grid_index_with_num_remaining(num_remaining: usize, side_length: u64) -> (u64, u64) {
    let total = side_length.pow(2);
    let flat_index = total - num_remaining as u64;
    (flat_index / side_length, flat_index % side_length)
}

struct State {
    grid: SquareGrid<Option<u64>>,
    remaining: HashSet<u64>,
}

fn search(state: State, map: &HashMap<u64, HashSet<u64>>, side_length: u64) -> Option<u64> {
    if state.remaining.is_empty() {
        // found it if no remining and grid is complete!
        dbg!(&state.grid);
        return Some(
            state
                .grid
                .at(side_length as i32 / 2, side_length as i32 / 2)
                .unwrap()
                .unwrap(),
        );
    }

    // determine all eligible states at this index

    // println!("{}", state.remaining.len());

    let (row, col) = grid_index_with_num_remaining(state.remaining.len(), side_length);
    let (row, col) = (row as i32, col as i32);

    // println!("{} {}", row, col);

    let possible: HashSet<u64> = [
        state.grid.at(row - 1, col), // top neighbour
        state.grid.at(row, col - 1), // left neighbour
    ]
    .iter()
    .flatten()
    .filter_map(|&node| *node)
    // .inspect(|x| {
    //     dbg!(&x);
    // })
    .map(|node| map.get(&node).unwrap())
    .fold(state.remaining.clone(), |acc, set| {
        acc.intersection(set).map(|n| *n).collect()
    });

    // if row == 0 && col == 0 {
    //     for thing in &possible {
    //         print!("{} ", thing);
    //     }
    //     println!("");
    // }

    // try all eligible states at next index, or return None if invalid index

    for next_id in possible {
        if let Some(result) = search(
            State {
                grid: {
                    let mut grid = state.grid.clone();
                    *grid.at_mut(row, col).unwrap() = Some(next_id);
                    grid
                },
                remaining: {
                    let mut rem = state.remaining.clone();
                    rem.remove(&next_id);
                    rem
                },
            },
            map,
            side_length,
        ) {
            return Some(result); // propagate solution
        }
    }

    // fail
    None
}

// ASSUMPTIONS:
// 1. grid side length is odd
// 2. every ID is in the list at least once
// 3. LHS of each instruction is unique
// 4. answer is unique
pub fn part_one(input: &str) -> Option<u64> {
    let (map, unique) = build_bidirectional_map(input);
    let max = unique.len();
    let side_length = max.isqrt();

    search(
        State {
            grid: SquareGrid::new(side_length),
            remaining: unique,
        },
        &map,
        side_length as u64,
    )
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
