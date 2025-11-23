fn number_of_one(input: &[u32], digit: usize) -> usize {
    input.iter().map(|v| *v & (1 << digit)).filter(|c| *c != 0).count()
}

fn part1(input: &[u32], digit_number: usize) -> u32 {
    let count_ones = (0..digit_number).map(|idx| number_of_one(input, idx)).collect::<Vec<_>>();
    let majority = input.len() / 2;
    let gamma = (0..digit_number).fold(0u32, |res, idx| if count_ones[idx] > majority { res | (1 << idx)} else { res });
    let epsilon = (!gamma) & ((1 << digit_number) - 1);

    gamma * epsilon
}

fn part2(input: &[u32], digit_number: usize) -> u32 {
    let mut o2_rating = 0;
    let mut co2_rating = 0;
    let mut remaining_vals = Vec::from(input);
    for idx in 0..digit_number {
        let num_ones = number_of_one(&remaining_vals, digit_number - idx - 1);
        if (num_ones > remaining_vals.len() / 2) || (((remaining_vals.len() % 2) == 0) && (num_ones == remaining_vals.len() / 2)) {
            remaining_vals = remaining_vals.into_iter().filter(|v| (*v & (1 << (digit_number - idx - 1)) != 0)).collect::<Vec<_>>();
        }
        else {
            remaining_vals = remaining_vals.into_iter().filter(|v| (*v & (1 << (digit_number - idx - 1)) == 0)).collect::<Vec<_>>();
        }
        if remaining_vals.len() == 1 {
            o2_rating = remaining_vals[0];
            break;
        }
    }

    let mut remaining_vals = Vec::from(input);
    for idx in 0..digit_number {
        let num_ones = number_of_one(&remaining_vals, digit_number - idx - 1);
        if (num_ones > remaining_vals.len() / 2) || (((remaining_vals.len() % 2) == 0) && (num_ones == remaining_vals.len() / 2)) {
            remaining_vals = remaining_vals.into_iter().filter(|v| (*v & (1 << (digit_number - idx - 1)) == 0)).collect::<Vec<_>>();
        }
        else {
            remaining_vals = remaining_vals.into_iter().filter(|v| (*v & (1 << (digit_number - idx - 1)) != 0)).collect::<Vec<_>>();
        }
        if remaining_vals.len() == 1 {
            co2_rating = remaining_vals[0];
            break;
        }
    }

    o2_rating * co2_rating
}

fn main() {
    let input_content = include_str!("../input");
    let mut input_lines = input_content.lines().peekable();
    let digit_number = input_lines.peek().unwrap().len();
    let input_content = input_lines.map(|s| u32::from_str_radix(s, 2).unwrap()).collect::<Vec<_>>();

    println!("Part 1 = {}", part1(&input_content, digit_number));
    println!("Part 2 = {}", part2(&input_content, digit_number));
}
