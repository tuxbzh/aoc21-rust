fn part1(input: &[u32]) -> usize {
    input.windows(2).filter(|&s| s[0] < s[1]).count()
}

fn part2(input: &[u32]) -> usize {
    let r = input
        .windows(3)
        .map(|s| s[0] + s[1] + s[2])
        .collect::<Vec<_>>();
    part1(&r)
}

fn main() {
    let input_str = include_str!("../input");
    let input = input_str
        .lines()
        .map(|l| l.parse::<u32>().unwrap())
        .collect::<Vec<_>>();

    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
