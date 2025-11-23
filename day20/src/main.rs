use std::{collections::BTreeSet, convert::Infallible, str::FromStr};

#[derive(Debug, Clone)]
struct Puzzle {
    algo: Vec<bool>,
    light: BTreeSet<(i32, i32)>,
    min_coord: (i32, i32),
    max_coord: (i32, i32),
    outside_light: bool,
}

impl Puzzle {
    fn transform_pixel(&self, coord: (i32, i32)) -> bool {
        let mut index: usize = 0;
        (-1..=1).for_each(|loff| {
            (-1..=1).for_each(|coff| {
                index <<= 1;
                if (coord.0 + loff < self.min_coord.0)
                    || (coord.0 + loff > self.max_coord.0)
                    || (coord.1 + coff < self.min_coord.1)
                    || (coord.1 + coff > self.max_coord.1)
                {
                    index |= self.outside_light as usize;
                } else {
                    index |= self.light.contains(&(coord.0 + loff, coord.1 + coff)) as usize;
                }
            })
        });
        self.algo[index]
    }

    fn transform_outside(&self) -> bool {
        if self.outside_light {
            self.algo[511]
        } else {
            self.algo[0]
        }
    }

    fn transform_step(&mut self) {
        let mut new_light = BTreeSet::new();
        (self.min_coord.0 - 1..=self.max_coord.0 + 1).for_each(|l| {
            (self.min_coord.1 - 1..=self.max_coord.1 + 1).for_each(|c| {
                if self.transform_pixel((l, c)) {
                    new_light.insert((l, c));
                }
            })
        });
        self.min_coord = (self.min_coord.0 - 1, self.min_coord.1 - 1);
        self.max_coord = (self.max_coord.0 + 1, self.max_coord.1 + 1);
        self.outside_light = self.transform_outside();
        self.light = new_light;
    }

    fn count_light(&self) -> usize {
        assert!(!self.outside_light);
        self.light.len()
    }
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();
        let first_line = lines.next().unwrap();
        let algo = first_line.chars().map(|c| c == '#').collect::<Vec<_>>();
        lines.next();
        let mut l_n = 0;
        let mut c_max = 0;
        let mut light = BTreeSet::new();
        while let Some(l) = lines.next() {
            l.chars().enumerate().for_each(|(c_n, c)| {
                if c == '#' {
                    light.insert((l_n, c_n as i32));
                    c_max = c_max.max(c_n);
                }
            });
            l_n += 1;
        }
        Ok(Puzzle {
            algo,
            light,
            min_coord: (0, 0),
            max_coord: (l_n - 1, c_max as i32),
            outside_light: false,
        })
    }
}

fn solve(puzzle: &mut Puzzle, iter: usize) -> usize {
    (0..iter).for_each(|_| {
        puzzle.transform_step();
    });
    puzzle.count_light()
}

fn main() {
    let input = include_str!("../input");
    let mut puzzle = input.parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", solve(&mut puzzle.clone(), 2));
    println!("Part 2 = {}", solve(&mut puzzle, 50));
}
