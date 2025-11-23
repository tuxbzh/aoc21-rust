use std::{str::FromStr, collections::HashSet};

#[derive(Debug, Default)]
struct Map {
    risk: Vec<Vec<u32>>,
}

impl FromStr for Map {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map: Map = Default::default();
        map.risk = s
            .lines()
            .map(|l| {
                l.chars()
                    .map(|c| c.to_digit(10).unwrap())
                    .collect::<Vec<_>>()
            })
            .collect();

        Ok(map)
    }
}

impl Map {
    fn neighbours_coords(&self, l: usize, c: usize, factor: usize) -> Vec<(usize, usize)> {
        let mut res = Vec::new();
        if c > 0 {
            res.push((l, c - 1));
        }
        if l > 0 {
            res.push((l - 1, c));
        }
        if l < self.risk.len() * factor - 1 {
            res.push((l + 1, c));
        }
        if c < self.risk[0].len() * factor - 1 {
            res.push((l, c + 1));
        }
        res
    }

    fn get_risk(&self, l: usize, c: usize) -> u32 {
        let inc = l / self.risk.len() + c / self.risk[0].len();
        let res = self.risk[l % self.risk.len()][c % self.risk[0].len()] + inc as u32;
        if res <= 9 { res } else { res - 9 }
    }
}

fn solve(map: &Map, factor: usize) -> u32 {
    let mut distances: Vec<Vec<u32>> = vec![vec![u32::MAX; map.risk[0].len() * factor]; map.risk.len() * factor];
    let mut unvisited: HashSet<(usize,usize)> = HashSet::new();
    (0..distances.len()).for_each(|l| (0..distances[l].len()).for_each(|c| { unvisited.insert((l,c)); }));
    unvisited.remove(&(0,0));

    distances[0][0] = 0;

    let mut node = (0, 0);

    loop {
        for (ll, cc) in map.neighbours_coords(node.0, node.1, factor) {
            if unvisited.contains(&(ll,cc)) && (distances[node.0][node.1] + map.get_risk(ll, cc) < distances[ll][cc]) {
                distances[ll][cc] = distances[node.0][node.1] + map.get_risk(ll, cc);
            }
        }
        unvisited.remove(&node);

        if unvisited.is_empty() || (node == (map.risk.len() * factor - 1, map.risk[0].len() * factor - 1)) {
            break;
        }

        node = *unvisited.iter().min_by_key(|(ll,cc)| distances[*ll][*cc]).unwrap();
    }

    distances[map.risk.len() * factor - 1][map.risk[0].len() * factor - 1]
}

fn main() {
    let input = include_str!("../input");
    let map = input.parse::<Map>().unwrap();
    println!("Part 1 = {}", solve(&map, 1));
    println!("Part 2 = {}", solve(&map, 5));
}
