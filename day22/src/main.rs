use regex::Regex;
use std::{collections::BTreeSet, convert::Infallible, str::FromStr};

#[derive(Debug, Clone, Copy)]
struct Cuboid {
    on: bool,
    x: (i64, i64),
    y: (i64, i64),
    z: (i64, i64),
}

impl FromStr for Cuboid {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let re = Regex::new(
            r"^(on|off) x=(-?\d+)\.\.(-?\d+),y=(-?\d+)\.\.(-?\d+),z=(-?\d+)\.\.(-?\d+)$",
        )
        .unwrap();
        let cap = re.captures(s).unwrap();
        Ok(Cuboid {
            on: (cap[1].to_string() == "on"),
            x: (cap[2].parse().unwrap(), cap[3].parse().unwrap()),
            y: (cap[4].parse().unwrap(), cap[5].parse().unwrap()),
            z: (cap[6].parse().unwrap(), cap[7].parse().unwrap()),
        })
    }
}

impl Cuboid {
    fn size(&self) -> i64 {
        (self.x.1 - self.x.0 + 1) * (self.y.1 - self.y.0 + 1) * (self.z.1 - self.z.0 + 1)
    }

    fn intersection(&self, other: &Cuboid) -> Option<Cuboid> {
        let res = Cuboid {
            on: true,
            x: (self.x.0.max(other.x.0), self.x.1.min(other.x.1)),
            y: (self.y.0.max(other.y.0), self.y.1.min(other.y.1)),
            z: (self.z.0.max(other.z.0), self.z.1.min(other.z.1)),
        };
        if (res.x.0 <= res.x.1) && (res.y.0 <= res.y.1) && (res.z.0 <= res.z.1) {
            return Some(res);
        }
        None
    }
}

#[derive(Debug)]
struct Puzzle(Vec<Cuboid>);

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Puzzle(
            s.lines().map(|l| l.parse::<Cuboid>().unwrap()).collect(),
        ))
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    let mut on = BTreeSet::new();
    puzzle
        .0
        .iter()
        .filter(|c| {
            (c.x.0 >= -50)
                && (c.x.1 <= 50)
                && (c.y.0 >= -50)
                && (c.y.1 <= 50)
                && (c.z.0 >= -50)
                && (c.z.1 <= 50)
        })
        .for_each(|c| {
            (c.x.0..=c.x.1).for_each(|x| {
                (c.y.0..=c.y.1).for_each(|y| {
                    (c.z.0..=c.z.1).for_each(|z| {
                        if c.on {
                            on.insert((x, y, z));
                        } else {
                            on.remove(&(x, y, z));
                        }
                    })
                })
            })
        });
    on.len()
}

fn part2(puzzle: &Puzzle) -> i64 {
    let mut cubs = Vec::new();

    for new_cub in &puzzle.0 {
        let mut new_cubs = Vec::new();
        if new_cub.on {
            new_cubs.push(*new_cub);
        }

        for other_c in &cubs {
            if let Some(mut intersect) = new_cub.intersection(other_c) {
                intersect.on = !other_c.on;
                new_cubs.push(intersect);
            }
        }
        cubs.extend(new_cubs);
    }

    cubs.iter()
        .map(|c| if c.on { c.size() } else { -c.size() })
        .sum()
}

fn main() {
    let input = include_str!("../input");
    let puzzle = input.parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
