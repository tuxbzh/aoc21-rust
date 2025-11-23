fn evolve(fishes: &[usize], days: usize) -> usize {
    let mut state = [0; 9];
    (0..9).for_each(|idx| state[idx] = fishes.iter().filter(|f| **f == idx).count());
    for _ in 0..days {
        let mut new_state = [0; 9];
        new_state[0..=7].copy_from_slice(&state[1..=8]);
        new_state[6] += state[0];
        new_state[8] = state[0];
        state = new_state;
    }
    state.into_iter().sum()
}

fn main() {
    let input = include_str!("../input");
    let fishes = input
        .trim()
        .split(',')
        .map(|n| n.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    println!("Part 1 = {}", evolve(&fishes, 80));
    println!("Part 2 = {}", evolve(&fishes, 256));
}
