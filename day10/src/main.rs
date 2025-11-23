enum ParseRes {
    Corrupted(usize),
    Incomplete(usize),
}

fn parse_line(line: &str) -> ParseRes {
    let mut stack = Vec::new();
    for c in line.chars() {
        match c {
            '(' | '[' | '{' | '<' => stack.push(c),
            ')' | ']' | '}' | '>' => {
                let pc = stack.pop().unwrap();
                if c == ')' && pc != '(' {
                    return ParseRes::Corrupted(3);
                }
                if c == ']' && pc != '[' {
                    return ParseRes::Corrupted(57);
                }
                if c == '}' && pc != '{' {
                    return ParseRes::Corrupted(1197);
                }
                if c == '>' && pc != '<' {
                    return ParseRes::Corrupted(25137);
                }
            }
            _ => unreachable!(),
        }
    }
    let mut res = 0;
    while let Some(c) = stack.pop() {
        res *= 5;
        res += match c {
            '(' => 1,
            '[' => 2,
            '{' => 3,
            '<' => 4,
            _ => unreachable!(),
        }
    }
    ParseRes::Incomplete(res)
}

fn part1(lines: &[&str]) -> usize {
    lines.iter().map(|l| if let ParseRes::Corrupted(r) = parse_line(*l) { r } else { 0 }).sum()
}

fn part2(lines: &[&str]) -> usize {
    let mut res = lines.iter().filter_map(|l| if let ParseRes::Incomplete(r) = parse_line(*l) { Some(r) } else {None} ).collect::<Vec<_>>();
    res.sort_unstable();
    res[res.len() / 2]
}

fn main() {
    let input = include_str!("../input");
    let lines = input.lines().collect::<Vec<_>>();
    println!("Part 1 = {}", part1(&lines));
    println!("Part 2 = {}", part2(&lines));
}
