use std::{convert::Infallible, str::FromStr};

#[derive(Debug)]
struct Puzzle(Vec<Vec<char>>);

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Puzzle(
            s.lines()
                .map(|l| l.chars().collect::<Vec<_>>())
                .collect::<Vec<_>>(),
        ))
    }
}

impl Puzzle {
    fn step(&mut self) -> bool {
        let mut res = false;
        let mut next = vec![vec![' '; self.0[0].len()]; self.0.len()];
        for l in 0..self.0.len() {
            for c in 0..self.0[l].len() {
                if self.0[l][c] == '>' {
                    if (self.0[l][(c + 1) % self.0[l].len()] != '>')
                        && (self.0[l][(c + 1) % self.0[l].len()] != 'v')
                    {
                        next[l][(c + 1) % self.0[l].len()] = '>';
                        res = true;
                    } else {
                        next[l][c] = '>';
                    }
                }
            }
        }
        for l in 0..self.0.len() {
            for c in 0..self.0[l].len() {
                if self.0[l][c] == 'v' {
                    if (next[(l + 1) % self.0.len()][c] != '>')
                        && (self.0[(l + 1) % self.0.len()][c] != 'v')
                    {
                        next[(l + 1) % self.0.len()][c] = 'v';
                        res = true;
                    } else {
                        next[l][c] = 'v';
                    }
                }
            }
        }
        self.0 = next;
        res
    }
}

fn part1(puzzle: &mut Puzzle) -> usize {
    let mut res = 1;
    while puzzle.step() {
        res += 1;
    }
    res
}

fn main() {
    let input = include_str!("../input");
    let mut puzzle = input.parse::<Puzzle>().unwrap();
    println!("Part 1 = {}", part1(&mut puzzle));
}
