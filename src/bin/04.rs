advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let mut total_instructions = 0;

    for str in input.split_whitespace() {
        let chars: Vec<_> = str
            .chars()
            .map(|char| match char {
                '?' => None,
                c => Some(c),
            })
            // minor optimization to remove trailing unknowns
            .rev()
            .skip_while(|v| v.is_none())
            .collect();

        // edge case all ?
        if chars.len() == 0 {
            total_instructions += 1;
            continue;
        }

        // try each slice from 1 -> n
        'slices: for length in 1..=chars.len() {
            let mut substr = Vec::<Option<char>>::with_capacity(length);
            substr.extend_from_slice(&chars[..length]);

            let remaining = &chars[length..];
            for (i, val) in remaining.iter().enumerate() {
                let instr = &mut substr[i % length];

                if instr.is_none() && val.is_some() {
                    *instr = *val; // make instr concrete
                } else if instr.is_some() && val.is_some() && instr != val {
                    continue 'slices; // instr didn't work!
                }
            }

            // made it through all remaining, so the instructions were good!
            total_instructions += length;
            break;
        }
    }

    Some(total_instructions as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let str: String = input.split_whitespace().collect();
    part_one(&str) // LOL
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
