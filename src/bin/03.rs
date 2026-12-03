use std::collections::HashSet;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let map: Vec<Vec<char>> = input
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut result = 0;

    // For each row
    for row_id in 0..map.len() {
        let row = &map[row_id];
        // For each tree
        for i in 0..row.len() {
            let slot = row[i];
            if slot == '.' {
                continue;
            }

            // Pair it with another tree
            for j in (i + 1)..row.len() {
                if row[j] == '.' {
                    continue;
                }

                // Check square distance row
                let r_row_id = row_id + (j - i);
                if r_row_id >= map.len() {
                    continue;
                }
                let r_row = &map[r_row_id];

                if r_row[i] == '#' && r_row[j] == '#' {
                    // println!("row_id:{} i:{} j:{} r_row_id{}", row_id, i, j, r_row_id);
                    result += 1;
                }
            }
        }
    }

    return Some(result);
}

pub fn part_two(input: &str) -> Option<u64> {
    let map: Vec<Vec<char>> = input
        .trim()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut result = 0;

    // For each row
    for i in 0..map.len() {
        // For each tree
        for j in 0..map[i].len() {
            if map[i][j] == '.' {
                continue;
            }

            // Pair it with another tree (now from the remaining spaces on the map)
            let mut validated: HashSet<(i64, i64)> = HashSet::new();

            for r_i in i..map.len() {
                for r_j in 0..map[r_i].len() {
                    let i_i64 = i as i64;
                    let j_i64 = j as i64;
                    let r_i_i64 = r_i as i64;
                    let r_j_i64 = r_j as i64;
                    let n_i64 = map.len() as i64;

                    if r_i == i && r_j <= j {
                        continue;
                    }

                    if map[r_i][r_j] == '.' {
                        continue;
                    }

                    // Check the opposite for a square
                    if r_j < j {
                        // Check to the right
                        let c_i_i64 = i_i64 + (j_i64 - r_j_i64);
                        let c_j_i64 = j_i64 + (r_i_i64 - i_i64);
                        let o_i_i64 = r_i_i64 + (j_i64 - r_j_i64);
                        let o_j_i64 = r_j_i64 + (r_i_i64 - i_i64);

                        if !validated.contains(&(c_i_i64, c_j_i64))
                            && c_i_i64 < n_i64
                            && c_j_i64 < n_i64
                            && o_i_i64 < n_i64
                            && o_j_i64 < n_i64
                            && map[c_i_i64 as usize][c_j_i64 as usize] == '#'
                            && map[o_i_i64 as usize][o_j_i64 as usize] == '#'
                        {
                            result += 1;
                            validated.insert((r_i_i64, r_j_i64));
                            // println!("right");
                            // println!("1: {} {}", i_i64, j_i64);
                            // println!("2: {} {}", r_i_i64, r_j_i64);
                            // println!("3: {} {}", c_i_i64, c_j_i64);
                            // println!("4: {} {}", o_i_i64, o_j_i64);
                            // println!("");
                        }
                    } else if r_j > j {
                        // Check to the left
                        let c_i_i64 = i_i64 + (r_j_i64 - j_i64);
                        let c_j_i64 = j_i64 - (r_i_i64 - i_i64);
                        let o_i_i64 = r_i_i64 + (r_j_i64 - j_i64);
                        let o_j_i64 = r_j_i64 - (r_i_i64 - i_i64);

                        if !validated.contains(&(c_i_i64, c_j_i64))
                            && c_j_i64 >= 0
                            && o_j_i64 >= 0
                            && c_i_i64 < n_i64
                            && c_j_i64 < n_i64
                            && o_i_i64 < n_i64
                            && o_j_i64 < n_i64
                            && map[c_i_i64 as usize][c_j_i64 as usize] == '#'
                            && map[o_i_i64 as usize][o_j_i64 as usize] == '#'
                        {
                            result += 1;
                            validated.insert((r_i_i64, r_j_i64));
                            // println!("left");
                            // println!("1: {} {}", i_i64, j_i64);
                            // println!("2: {} {}", r_i_i64, r_j_i64);
                            // println!("3: {} {}", c_i_i64, c_j_i64);
                            // println!("4: {} {}", o_i_i64, o_j_i64);
                            // println!("");
                        }
                    }

                    // If present add contiguous corner to validated
                }
            }
        }
    }

    return Some(result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }
}
