use std::collections::HashSet;

fn neighbours_coords(data: &Vec<Vec<u32>>, l: usize, c: usize) -> Vec<(usize, usize)> {
    let mut res = Vec::new();
    if c > 0 {
        if l > 0 {
            res.push((l - 1, c - 1));
        }
        res.push((l, c - 1));
        if l < data.len() - 1 {
            res.push((l + 1, c - 1));
        }
    }
    if l > 0 {
        res.push((l - 1, c));
    }
    if l < data.len() - 1 {
        res.push((l + 1, c));
    }
    if c < data[l].len() - 1 {
        if l > 0 {
            res.push((l - 1, c + 1));
        }
        res.push((l, c + 1));
        if l < data.len() - 1 {
            res.push((l + 1, c + 1));
        }
    }
    res
}

fn step(data: &mut Vec<Vec<u32>>) -> usize {
    let mut res = 0;
    let mut flashed = HashSet::new();
    data.iter_mut()
        .for_each(|l| l.iter_mut().for_each(|d| *d += 1));
    loop {
        let mut stop = true;
        for l in 0..data.len() {
            for c in 0..data[l].len() {
                if (data[l][c] > 9) && !flashed.contains(&(l, c)) {
                    flashed.insert((l, c));
                    neighbours_coords(data, l, c)
                        .iter()
                        .for_each(|(ll, cc)| data[*ll][*cc] += 1);
                    stop = false;
                    res += 1;
                }
            }
        }
        if stop {
            break;
        }
    }
    data.iter_mut().for_each(|l| {
        l.iter_mut().for_each(|d| {
            if *d > 9 {
                *d = 0
            }
        })
    });
    res
}

fn part1(data: &mut Vec<Vec<u32>>) -> usize {
    (0..100).map(|_| step(data)).sum()
}

fn part2(data: &mut Vec<Vec<u32>>) -> usize {
    let mut res = 0;
    loop {
        if step(data) == 100 {
            return res + 1;
        }
        res += 1;
    }
}

fn main() {
    let input = include_str!("../input");
    let mut data = input
        .lines()
        .map(|l| {
            l.chars()
                .map(|c| c.to_digit(10).unwrap())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    println!("Part 1 = {}", part1(&mut data.clone()));
    println!("Part 2 = {}", part2(&mut data));
}
