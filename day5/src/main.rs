use regex::Regex;
use std::{collections::HashMap, str::FromStr};

#[derive(Debug)]
struct Line {
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
}

impl FromStr for Line {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let re = Regex::new(r"^(\d+),(\d+) -> (\d+),(\d+)$").unwrap();
        let cap = re.captures(s).unwrap();
        let x1 = cap[1].parse::<i32>().unwrap();
        let y1 = cap[2].parse::<i32>().unwrap();
        let x2 = cap[3].parse::<i32>().unwrap();
        let y2 = cap[4].parse::<i32>().unwrap();

        Ok(Line { x1, y1, x2, y2 })
    }
}

fn solve(lines: &[Line], diag: bool) -> usize {
    let mut points = HashMap::new();
    for line in lines {
        if !((line.x1 == line.x2) || (line.y1 == line.y2) || diag) {
            continue;
        }

        let xd = (line.x2 - line.x1).signum();
        let yd = (line.y2 - line.y1).signum();

        let mut x = line.x1;
        let mut y = line.y1;
        loop {
            let p = points.entry((x, y)).or_insert(0);
            *p += 1;
            if (x == line.x2) && (y == line.y2) {
                break;
            }
            x += xd;
            y += yd;
        }
    }
    points.into_values().filter(|v| *v > 1).count()
}

fn main() {
    let input = include_str!("../input");
    let lines = input
        .lines()
        .map(|s| s.parse::<Line>().unwrap())
        .collect::<Vec<_>>();

    println!("Part 1 = {}", solve(&lines, false));
    println!("Part 2 = {}", solve(&lines, true));
}
