use std::{
    collections::{HashMap, HashSet},
    process::id,
};

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let lines: Vec<&str> = input.trim().lines().collect();
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in lines {
        let parts: Vec<&str> = line.split("-").collect();
        let id = parts[0].parse::<usize>().unwrap();
        let other_ids: Vec<usize> = parts[1]
            .split(",")
            .map(|x| x.parse::<usize>().unwrap())
            .collect();

        for &other_id in &other_ids {
            graph.entry(id).or_default().insert(other_id);
            graph.entry(other_id).or_default().insert(id);
        }
    }

    // Build indices
    let n = graph.len();
    let mut i_to_id: Vec<usize> = vec![0; n];
    let mut id_to_i: HashMap<usize, usize> = HashMap::new();
    for (i, id) in graph.keys().enumerate() {
        i_to_id[i] = *id;
        id_to_i.insert(*id, i);
    }

    // Floyd-Warshall O(n^3)
    let mut dist: Vec<Vec<u64>> = vec![vec![u64::MAX / 2; n]; n];

    for (node, adjacent) in &graph {
        let node_i = *id_to_i.get(node).unwrap();
        dist[node_i][node_i] = 0;

        for adj in adjacent {
            let adj_i = *id_to_i.get(adj).unwrap();
            dist[node_i][adj_i] = 1;
        }
    }

    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                if dist[i][j] > dist[i][k] + dist[k][j] {
                    dist[i][j] = dist[i][k] + dist[k][j];
                }
            }
        }
    }

    // Find smallest max distance
    let mut result = 0;
    let mut smallest_max = u64::MAX;

    for (i, dists) in dist.iter().enumerate() {
        let max = dists.iter().max().unwrap();
        if smallest_max > *max {
            result = i;
            smallest_max = *max;
        }
    }

    return Some((i_to_id[result]) as u64);
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
