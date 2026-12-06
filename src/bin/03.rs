use std::collections::{HashMap, HashSet};
use std::hash::Hash;

advent_of_code::solution!(3);

struct GridSet<T: Hash + Eq> {
    rows: HashMap<i32, HashMap<i32, HashSet<T>>>,
}

impl<T: Hash + Eq> GridSet<T> {
    fn new() -> Self {
        GridSet {
            rows: HashMap::new(),
        }
    }

    fn add(&mut self, row: i32, col: i32, val: T) -> bool {
        let row = self.rows.entry(row).or_default();
        let col = row.entry(col).or_default();

        col.insert(val)
    }

    fn has(&self, row: i32, col: i32, val: &T) -> bool {
        let Some(row) = self.rows.get(&row) else {
            return false;
        };
        let Some(col) = row.get(&col) else {
            return false;
        };

        col.contains(val)
    }

    // fn remove(&mut self, row: i32, col: i32, val: &T) -> bool {
    //     false
    // }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid_set = GridSet::<i32>::new();
    let mut squares = 0;

    // iterate left to right, top to bottom
    for (row, row_str) in input.split_whitespace().enumerate() {
        let row = row as i32;
        let mut trees_in_col: Vec<i32> = vec![];

        for (col, char) in row_str.chars().enumerate() {
            if char != '#' {
                // only do work if tree
                continue;
            }
            let col = col as i32;

            for prev_col in &trees_in_col {
                // add to the grid set all of the tree pairs in the row so far
                grid_set.add(row, *prev_col, col);

                let square_side_length = col - prev_col;
                if grid_set.has(row - square_side_length, *prev_col, &col) {
                    // found a square!
                    squares += 1;
                }
            }
            trees_in_col.push(col);
        }
    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid_set = GridSet::<(i32, i32)>::new();
    let mut prev_trees: Vec<(i32, i32)> = vec![];
    let mut squares = 0;

    // iterate left to right, top to bottom
    for (row, row_str) in input.split_whitespace().enumerate() {
        let row = row as i32;

        for (col, char) in row_str.chars().enumerate() {
            if char != '#' {
                // only do work if tree
                continue;
            }
            let col = col as i32;

            for (prev_row, prev_col) in &prev_trees {
                // add to the grid set all of the tree pairs from ALL prev trees
                grid_set.add(*prev_row, *prev_col, (row, col));

                let square_horiz_length = col - prev_col;
                let square_vert_length = row - prev_row;

                if grid_set.has(
                    *prev_row - square_horiz_length,
                    *prev_col + square_vert_length,
                    &(row - square_horiz_length, col + square_vert_length),
                ) {
                    // found a square!
                    squares += 1;
                }
            }
            prev_trees.push((row, col));
        }
    }

    Some(squares)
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
