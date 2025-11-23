use std::{fmt::Debug, str::FromStr};

#[derive(Default, Debug, Clone)]
struct Board {
    content: Vec<Vec<(usize, bool)>>,
}

impl Board {
    fn win(&self) -> bool {
        self.content.iter().any(|l| l.iter().all(|n| n.1))
            || (0..self.content[0].len()).any(|idx| self.content.iter().all(|l| l[idx].1))
    }
    fn mark(&mut self, n: usize) -> bool {
        self.content.iter_mut().for_each(|l| {
            l.iter_mut().for_each(|v| {
                if v.0 == n {
                    v.1 = true;
                }
            })
        });
        self.win()
    }
    fn sum_unmarked(&self) -> usize {
        self.content
            .iter()
            .map(|l| l.iter().filter(|v| !v.1).map(|v| v.0).sum::<usize>())
            .sum()
    }
}

#[derive(Default, Debug, Clone)]
struct Puzzle {
    boards: Vec<Board>,
    numbers: Vec<usize>,
}

impl FromStr for Puzzle {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut puzzle: Puzzle = Default::default();
        let mut lines = s.lines();
        puzzle.numbers = lines
            .next()
            .unwrap()
            .split(',')
            .map(|s| s.parse::<usize>().unwrap())
            .collect();
        lines.next();
        let mut board: Board = Default::default();
        for l in lines {
            if l.is_empty() {
                puzzle.boards.push(board);
                board = Default::default();
                continue;
            }
            let puzzle_line = l
                .split_ascii_whitespace()
                .map(|s| (s.parse::<usize>().unwrap(), false))
                .collect::<Vec<_>>();
            board.content.push(puzzle_line);
        }
        puzzle.boards.push(board);
        Ok(puzzle)
    }
}

fn part1(puzzle: &mut Puzzle) -> usize {
    for n in &puzzle.numbers {
        for board in &mut puzzle.boards {
            if board.mark(*n) {
                return board.sum_unmarked() * n;
            }
        }
    }
    panic!("No winner");
}

fn part2(puzzle: &mut Puzzle) -> usize {
    let mut remaining_boards = puzzle.boards.clone();
    let mut next_boards: Vec<Board> = Vec::new();

    for n in &puzzle.numbers {
        let remaining_boards_num = remaining_boards.len();
        for mut board in remaining_boards {
            if remaining_boards_num != 1 {
                if !board.mark(*n) {
                    next_boards.push(board);
                }
            } else if board.mark(*n) {
                return board.sum_unmarked() * n;
            } else {
                next_boards.push(board);
            }
        }
        remaining_boards = next_boards;
        next_boards = Vec::new();
    }
    panic!("No winner");
}

fn main() {
    let input = include_str!("../input");
    let mut puzzle = Puzzle::from_str(input).unwrap();
    println!("Part 1 = {}", part1(&mut puzzle.clone()));
    println!("Part 2 = {}", part2(&mut puzzle));
}
