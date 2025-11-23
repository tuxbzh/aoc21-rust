use std::{collections::HashMap, str::FromStr};

#[derive(Debug, Default)]
struct Map {
    height: Vec<Vec<u32>>,
}

impl FromStr for Map {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut map: Map = Default::default();
        map.height = s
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
    fn neighbours_coords(&self, l: usize, c: usize) -> Vec<(usize, usize)> {
        let mut res = Vec::new();
        if c > 0 {
            res.push((l, c - 1));
        }
        if l > 0 {
            res.push((l - 1, c));
        }
        if l < self.height.len() - 1 {
            res.push((l + 1, c));
        }
        if c < self.height[l].len() - 1 {
            res.push((l, c + 1));
        }
        res
    }
}

fn part1(map: &Map) -> u32 {
    (0..map.height.len())
        .map(|l| {
            (0..map.height[l].len())
                .map(|c| {
                    if map
                        .neighbours_coords(l, c)
                        .iter()
                        .all(|(ll, cc)| map.height[*ll][*cc] > map.height[l][c])
                    {
                        map.height[l][c] + 1
                    } else {
                        0
                    }
                })
                .sum::<u32>()
        })
        .sum()
}

fn propagate(
    map: &Map,
    basins: &mut Vec<Vec<Option<usize>>>,
    basins_sizes: &mut HashMap<usize, usize>,
    basin_num: usize,
    l: usize,
    c: usize,
) {
    if map.height[l][c] == 9 {
        return;
    }

    if let Some(bn) = basins[l][c] {
        if bn != basin_num {
            panic!("Issue during propagation of basin number!")
        }
        return;
    }

    basins[l][c] = Some(basin_num);

    let e = basins_sizes.entry(basin_num).or_insert(0);
    *e += 1;

    for nc in map.neighbours_coords(l, c) {
        propagate(map, basins, basins_sizes, basin_num, nc.0, nc.1);
    }
}

fn part2(map: &Map) -> usize {
    let mut basins: Vec<Vec<Option<usize>>> =
        vec![vec![None; map.height[0].len()]; map.height.len()];
    let mut basins_sizes: HashMap<usize, usize> = HashMap::new();
    let mut basin_num = 0;

    for l in 0..map.height.len() {
        for c in 0..map.height[l].len() {
            if basins[l][c].is_some() || map.height[l][c] == 9 {
                continue;
            }
            propagate(map, &mut basins, &mut basins_sizes, basin_num, l, c);
            basin_num += 1;
        }
    }

    let mut sizes = basins_sizes.into_values().collect::<Vec<_>>();
    sizes.sort_unstable();

    sizes[sizes.len() - 1] * sizes[sizes.len() - 2] * sizes[sizes.len() - 3]
}

fn main() {
    let input = include_str!("../input");
    let map = input.parse::<Map>().unwrap();
    println!("Part 1 = {}", part1(&map));
    println!("Part 2 = {}", part2(&map));
}
