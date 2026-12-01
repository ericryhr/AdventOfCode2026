use std::{cmp::Reverse, collections::HashMap};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let ids: Vec<u64> = input
        .trim()
        .lines()
        .map(|x| x.parse::<u64>().unwrap())
        .collect();

    let mut id_counts: HashMap<u64, u64> = HashMap::new();

    for id in ids {
        let id_count = id_counts.entry(id).or_insert(0);
        *id_count += 1;
    }

    let mut most_frequent: Vec<(&u64, &u64)> = id_counts.iter().collect();
    most_frequent.sort_by_key(|a| Reverse(a.1));

    let result = most_frequent[0].0 * most_frequent[1].0 * most_frequent[2].0;

    return Some(result);
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids: Vec<u64> = input
        .trim()
        .lines()
        .map(|x| x.parse::<u64>().unwrap())
        .collect();

    let mut id_counts: HashMap<u64, u64> = HashMap::new();

    for id in ids {
        let id_count = id_counts.entry(id).or_insert(0);
        *id_count += 1;
    }

    let mut most_frequent: Vec<(&u64, &u64)> = id_counts.iter().collect();
    most_frequent.sort_by_key(|a| a.1);

    let result = most_frequent[0].0 * most_frequent[1].0 * most_frequent[2].0;

    return Some(result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
