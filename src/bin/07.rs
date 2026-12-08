use std::collections::HashMap;

use nalgebra::Vector2;
use regex::regex;

advent_of_code::solution!(7);

enum Instruction<'a> {
    Point { coordinate: Vector2<i32> },
    Relative { to: &'a str, offset: Vector2<i32> },
    Between { a: &'a str, b: &'a str },
}

fn parse_instructions(input: &str) -> HashMap<&str, Instruction<'_>> {
    let mut map = HashMap::new();
    for line in input.split('\n').filter(|l| !l.is_empty()) {
        if let Some(caps) = regex!(r"^(\S+) is at (\d+),(\d+)$").captures(line) {
            map.insert(
                caps.get(1).unwrap().as_str(),
                Instruction::Point {
                    coordinate: Vector2::new(
                        caps.get(2).unwrap().as_str().parse().unwrap(),
                        caps.get(3).unwrap().as_str().parse().unwrap(),
                    ),
                },
            );
        } else if let Some(caps) =
            regex!(r"^(\S+) is ([+-]\d+),([+-]\d+) from (\S+)$").captures(line)
        {
            map.insert(
                caps.get(1).unwrap().as_str(),
                Instruction::Relative {
                    to: caps.get(4).unwrap().as_str(),
                    offset: Vector2::new(
                        caps.get(2).unwrap().as_str().parse().unwrap(),
                        caps.get(3).unwrap().as_str().parse().unwrap(),
                    ),
                },
            );
        } else if let Some(caps) = regex!(r"^(\S+) is between (\S+) and (\S+)$").captures(line) {
            map.insert(
                caps.get(1).unwrap().as_str(),
                Instruction::Between {
                    a: caps.get(2).unwrap().as_str(),
                    b: caps.get(3).unwrap().as_str(),
                },
            );
        } else {
            unreachable!("must be one of the above patterns");
        }
    }
    map
}

fn resolve(label: &str, instructions: &HashMap<&str, Instruction>) -> Vector2<i32> {
    let instr = instructions.get(label).expect("must have valid label");
    match instr {
        Instruction::Point { coordinate } => coordinate.clone(),
        Instruction::Relative { to, offset } => resolve(to, instructions) + offset,
        Instruction::Between { a, b } => (resolve(a, instructions) + resolve(b, instructions)) / 2,
    }
}

fn resolve_cache<'a>(
    label: &'a str,
    instructions: &'a HashMap<&str, Instruction>,
    cache: &mut HashMap<&'a str, Option<Vector2<i32>>>,
) -> Option<Vector2<i32>> {
    cache.get(label).cloned().unwrap_or_else(|| {
        let Some(instr) = instructions.get(label) else {
            return None;
        };
        let coord = match instr {
            Instruction::Point { coordinate } => coordinate.clone(),
            Instruction::Relative { to, offset } => {
                resolve_cache(to, instructions, cache)? + offset
            }
            Instruction::Between { a, b } => {
                (resolve_cache(a, instructions, cache)? + resolve_cache(b, instructions, cache)?)
                    / 2
            }
        };
        cache.insert(label, Some(coord));
        Some(coord)
    })
}

pub fn part_one(input: &str) -> Option<String> {
    let instructions = parse_instructions(input);
    let coord = resolve("SHOVEL", &instructions);
    Some(format!("{},{}", coord.x, coord.y))
}

pub fn part_two(input: &str) -> Option<String> {
    let instructions = parse_instructions(input);
    let mut resolved = HashMap::<&str, Option<Vector2<i32>>>::new();

    for instruction in instructions.keys() {
        resolve_cache(&instruction, &instructions, &mut resolved);
    }

    for thing in resolved {
        println!(
            "{}     {},{}",
            thing.0,
            thing.1.map(|t| t.x.to_string()).unwrap_or("-".to_string()),
            thing.1.map(|t| t.y.to_string()).unwrap_or("-".to_string()),
        );
    }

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
