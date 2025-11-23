use std::collections::HashMap;

fn process(state: &HashMap<(u8, u8), usize>, rules: &HashMap<(u8, u8), u8>) -> HashMap<(u8, u8), usize> {
    let mut res = HashMap::new();

    for (k, v) in state.iter() {
        let p = rules.get(k).unwrap();
        *res.entry((k.0, *p)).or_insert(0) += *v;
        *res.entry((*p, k.1)).or_insert(0) += *v;
    }

    res
}

fn solve(start: &str, rules: &HashMap<(u8, u8), u8>, iter: usize) -> usize {
    let mut state = HashMap::new();
    start.as_bytes().windows(2).for_each(|s| {
        *state.entry((s[0], s[1])).or_insert(0) += 1;
    });

    for _ in 0..iter {
        state = process(&state, rules);
    }

    let mut count = HashMap::new();
    for (k, v) in state.iter() {
        *count.entry(k.0).or_insert(0) += v;
        *count.entry(k.1).or_insert(0) += v;
    }
    let min = *count.values().min().unwrap() / 2;
    let max = *count.values().max().unwrap() / 2;
    max - min
}

fn main() {
    let input = include_str!("../input");
    let mut lines = input.lines();
    let start = lines.next().unwrap().to_string();
    lines.next();
    let mut insertion_rules = HashMap::new();
    while let Some(l) = lines.next() {
        let mut split = l.split(" -> ");
        let seq = split.next().unwrap().to_string().into_bytes();
        let ins = split.next().unwrap().chars().next().unwrap() as u8;
        insertion_rules.insert((seq[0], seq[1]), ins);
    }
    println!("Part 1 = {}", solve(&start, &insertion_rules, 10));
    println!("Part 2 = {}", solve(&start, &insertion_rules, 40));
}
