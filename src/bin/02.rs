use std::collections::HashMap;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let instructions: Vec<char> = input.trim().chars().collect();
    let positions = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut result = 0;
    let mut current_pos: i64 = 0;
    for c in &instructions {
        let pos = *positions.get(c).unwrap() as i64;
        let mut m = pos - current_pos;
        if m <= 0 {
            m += positions.len() as i64;
        }

        result += m;
        current_pos = pos;
    }

    return Some(result as u64);
}

pub fn part_two(input: &str) -> Option<u64> {
    let instructions: Vec<char> = input.trim().chars().collect();
    let positions = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut counts = Vec::from([0, 0, 0, 0, 0, 0]);

    for c in instructions {
        let pos = *positions.get(&c).unwrap() as usize;
        counts[pos] += 1;
    }

    let mut result = 0;
    for (i, count) in counts.iter().enumerate() {
        if i == 0 {
            result += count * counts.len();
        } else {
            if *count > 0 {
                result += counts.len() - 1;
                result += (count - 1) * counts.len();
            } else {
                result -= 1;
            }
        }
    }

    return Some(result as u64);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(33));
    }
}
