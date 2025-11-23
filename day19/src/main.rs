use std::{collections::HashSet, convert::Infallible, str::FromStr};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Coord(i32, i32, i32);

impl Coord {
    fn rotate(&self, rotate_num: usize) -> Coord {
        match rotate_num {
            0 => Coord(self.0, self.1, self.2),
            1 => Coord(self.0, self.2, -self.1),
            2 => Coord(self.0, -self.1, -self.2),
            3 => Coord(self.0, -self.2, self.1),
            4 => Coord(-self.0, -self.1, self.2),
            5 => Coord(-self.0, -self.2, -self.1),
            6 => Coord(-self.0, self.1, -self.2),
            7 => Coord(-self.0, self.2, self.1),
            8 => Coord(self.1, -self.0, self.2),
            9 => Coord(self.1, -self.2, -self.0),
            10 => Coord(self.1, self.0, -self.2),
            11 => Coord(self.1, self.2, self.0),
            12 => Coord(-self.1, self.0, self.2),
            13 => Coord(-self.1, self.2, -self.0),
            14 => Coord(-self.1, -self.0, -self.2),
            15 => Coord(-self.1, -self.2, self.0),
            16 => Coord(self.2, self.1, -self.0),
            17 => Coord(self.2, -self.0, -self.1),
            18 => Coord(self.2, -self.1, self.0),
            19 => Coord(self.2, self.0, self.1),
            20 => Coord(-self.2, -self.1, -self.0),
            21 => Coord(-self.2, self.0, -self.1),
            22 => Coord(-self.2, self.1, self.0),
            23 => Coord(-self.2, -self.0, self.1),
            _ => panic!(),
        }
    }

    fn transform(&self, rotate_num: usize, scanner_pos: &Coord) -> Coord {
        let after_rot = self.rotate(rotate_num);
        Coord(
            scanner_pos.0 + after_rot.0,
            scanner_pos.1 + after_rot.1,
            scanner_pos.2 + after_rot.2,
        )
    }

    fn get_possible_scanner_position(&self, other: &Coord) -> Vec<Coord> {
        (0..24)
            .map(|r| other.rotate(r))
            .map(|o| Coord(self.0 - o.0, self.1 - o.1, self.2 - o.2))
            .collect()
    }

    fn distance(&self, other: &Coord) -> i32 {
        (self.0 - other.0).abs() + (self.1 - other.1).abs() + (self.2 - other.2).abs()
    }
}

#[derive(Debug)]
struct Scanner {
    beacons: Vec<Coord>,
    pos: Coord,
}

impl Scanner {
    fn transform(&mut self, rotate_num: usize, scanner_pos: &Coord) {
        self.beacons
            .iter_mut()
            .for_each(|c| *c = c.transform(rotate_num, scanner_pos));
    }
}

#[derive(Debug)]
struct Puzzle {
    scanners: Vec<Scanner>,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut scanners = Vec::new();
        let mut scanner = Scanner {
            beacons: Vec::new(),
            pos: Coord(0, 0, 0),
        };
        for l in s.lines() {
            if l.starts_with("--- scanner") {
                continue;
            }
            if l.is_empty() {
                if !scanner.beacons.is_empty() {
                    scanners.push(scanner);
                    scanner = Scanner {
                        beacons: Vec::new(),
                        pos: Coord(0, 0, 0),
                    };
                }
                continue;
            }
            let mut sp = l.split(',');
            let x = sp.next().unwrap().parse::<i32>().unwrap();
            let y = sp.next().unwrap().parse::<i32>().unwrap();
            let z = sp.next().unwrap().parse::<i32>().unwrap();
            scanner.beacons.push(Coord(x, y, z));
        }
        if !scanner.beacons.is_empty() {
            scanners.push(scanner);
        }
        Ok(Puzzle { scanners })
    }
}

fn solve(puzzle: &mut Puzzle) -> (usize, i32) {
    let mut visited_scanners = HashSet::new();
    let mut scanners_to_visit = vec![0];

    while let Some(starting_scanner_num) = scanners_to_visit.pop() {
        visited_scanners.insert(starting_scanner_num);
        for first_beacon_num in 0..puzzle.scanners[starting_scanner_num].beacons.len() {
            let beacon = puzzle.scanners[starting_scanner_num].beacons[first_beacon_num];

            for scanner_num in 0..puzzle.scanners.len() {
                if scanner_num == starting_scanner_num {
                    continue;
                }
                'a: for other_beacon_num in 0..puzzle.scanners[scanner_num].beacons.len() {
                    let other_beacon = puzzle.scanners[scanner_num].beacons[other_beacon_num];
                    let possible_scanner_pos = beacon.get_possible_scanner_position(&other_beacon);
                    for rotate_num in 0..possible_scanner_pos.len() {
                        let mut matching = 0;
                        for beacon_num in 0..puzzle.scanners[scanner_num].beacons.len() {
                            let transformed_beacon = puzzle.scanners[scanner_num].beacons
                                [beacon_num]
                                .transform(rotate_num, &possible_scanner_pos[rotate_num]);
                            if puzzle.scanners[starting_scanner_num]
                                .beacons
                                .contains(&transformed_beacon)
                            {
                                matching += 1;
                            }
                        }
                        if matching >= 12 {
                            if !visited_scanners.contains(&scanner_num)
                                && !scanners_to_visit.contains(&scanner_num)
                            {
                                puzzle.scanners[scanner_num]
                                    .transform(rotate_num, &possible_scanner_pos[rotate_num]);
                                puzzle.scanners[scanner_num].pos = possible_scanner_pos[rotate_num];
                                scanners_to_visit.push(scanner_num);
                            }

                            break 'a;
                        }
                    }
                }
            }
        }
    }

    let mut unique_beacons = HashSet::new();
    puzzle.scanners.iter().for_each(|s| {
        s.beacons.iter().for_each(|b| {
            unique_beacons.insert(*b);
        })
    });

    let mut max_distance = 0;
    puzzle.scanners.iter().for_each(|s| {
        puzzle.scanners.iter().for_each(|ss| {
            max_distance = max_distance.max(s.pos.distance(&ss.pos));
        })
    });
    (unique_beacons.len(), max_distance)
}

fn main() {
    let input = include_str!("../input");
    let mut puzzle = input.parse::<Puzzle>().unwrap();
    let res = solve(&mut puzzle);
    println!("Part 1 = {}", res.0);
    println!("Part 2 = {}", res.1);
}
