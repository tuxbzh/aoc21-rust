use std::convert::identity;

fn solve<F>(pos: &[i32], cost_fn: F) -> i32
where
    F: Fn(i32) -> i32,
{
    let min = *pos.iter().min().unwrap();
    let max = *pos.iter().max().unwrap();
    (min..=max)
        .map(|c| (c, pos.iter().map(|p| cost_fn((p - c).abs())).sum::<i32>()))
        .min_by_key(|(_, v)| *v)
        .unwrap()
        .1
}

fn main() {
    let input = include_str!("../input");
    let pos = input
        .trim()
        .split(',')
        .map(|s| s.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    println!("Part 1 = {}", solve(&pos, identity));
    println!("Part 2 = {}", solve(&pos, |d| d * (d + 1) / 2));
}
