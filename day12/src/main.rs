use std::{collections::HashMap, str::FromStr};

#[derive(Debug)]
struct Map {
    map: HashMap<String, Vec<String>>,
}

impl FromStr for Map {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map = HashMap::new();
        s.lines().for_each(|l| {
            let mut sp = l.split('-');
            let start = sp.next().unwrap();
            let end = sp.next().unwrap();
            let e = map.entry(start.to_string()).or_insert_with(Vec::new);
            e.push(end.to_string());
            let e = map.entry(end.to_string()).or_insert_with(Vec::new);
            e.push(start.to_string());
        });
        Ok(Map { map })
    }
}

impl Map {
    fn paths(&self, node: &str, mut current_path: Vec<String>, part2: bool) -> Vec<Vec<String>> {
        if node == "end" {
            current_path.push(node.to_string());
            return vec![current_path];
        }
        if current_path.contains(&node.to_string()) && (node.to_ascii_lowercase() == *node) {
            if !part2 || contains_small_cave_twice(&current_path) {
                return Vec::new();
            }
        }
        current_path.push(node.to_string());

        self.map
            .get(node)
            .unwrap()
            .iter()
            .filter(|n| **n != "start")
            .flat_map(|n| self.paths(n, current_path.clone(), part2))
            .collect::<Vec<_>>()
    }
}

fn contains_small_cave_twice(path: &[String]) -> bool {
    for i in 0..(path.len() - 1) {
        for j in (i + 1)..path.len() {
            if (path[i] == path[j]) && (path[i].to_ascii_lowercase() == path[i]) {
                return true;
            }
        }
    }
    false
}

fn part1(map: &Map) -> usize {
    map.paths(&"start".to_string(), Vec::new(), false).len()
}

fn part2(map: &Map) -> usize {
    map.paths(&"start".to_string(), Vec::new(), true).len()
}

fn main() {
    let input = include_str!("../input");
    let map = input.parse::<Map>().unwrap();
    println!("Part 1 = {}", part1(&map));
    println!("Part 2 = {}", part2(&map));
}
