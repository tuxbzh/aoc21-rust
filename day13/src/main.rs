use std::{collections::HashSet, str::FromStr};

#[derive(Debug, Default)]
struct Data {
    points: HashSet<(usize, usize)>,
    folds: Vec<(usize, usize)>,
}

impl FromStr for Data {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut res: Data = Default::default();
        for l in s.lines() {
            if l.is_empty() {
                continue;
            }
            if l.starts_with("fold along x") {
                res.folds.push((l[13..].parse::<usize>().unwrap(), 0));
                continue;
            }
            if l.starts_with("fold along y") {
                res.folds.push((0, l[13..].parse::<usize>().unwrap()));
                continue;
            }
            let mut p = l.split(',');
            let x = p.next().unwrap().parse::<usize>().unwrap();
            let y = p.next().unwrap().parse::<usize>().unwrap();
            res.points.insert((x, y));
        }
        Ok(res)
    }
}

impl Data {
    fn fold_once(&mut self) {
        let (fx, fy) = self.folds.remove(0);
        self.points = self
            .points
            .iter()
            .filter_map(|(x, y)| {
                if fx != 0 {
                    if *x < fx {
                        Some((*x, *y))
                    } else if *x > fx {
                        Some((2 * fx - *x, *y))
                    } else {
                        None
                    }
                } else {
                    if *y < fy {
                        Some((*x, *y))
                    } else if *y > fy {
                        Some((*x, 2 * fy - *y))
                    } else {
                        None
                    }
                }
            })
            .collect();
    }

    fn display(&self) {
        let max_x = self.points.iter().map(|(x, _)| *x).max().unwrap();
        let max_y = self.points.iter().map(|(_, y)| *y).max().unwrap();
        for y in 0..=max_y {
            for x in 0..=max_x {
                if self.points.contains(&(x, y)) {
                    print!("#");
                } else {
                    print!(" ");
                }
            }
            println!();
        }
    }
}

fn part1(data: &mut Data) -> usize {
    data.fold_once();
    data.points.len()
}

fn part2(data: &mut Data) {
    while !data.folds.is_empty() {
        data.fold_once();
    }
    data.display();
}

fn main() {
    let input = include_str!("../input");
    let mut data = input.parse::<Data>().unwrap();
    println!("Part 1 = {}", part1(&mut data));
    println!("Part 2");
    part2(&mut data);
}
