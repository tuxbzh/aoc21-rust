fn intercept(target: ((i32, i32), (i32, i32)), mut velocity: (i32, i32)) -> bool {
    let mut pos = (0, 0);
    loop {
        pos.0 += velocity.0;
        pos.1 += velocity.1;
        if velocity.0 > 0 {
            velocity.0 -= 1;
        }
        velocity.1 -= 1;
        if (pos.0 >= target.0 .0)
            && (pos.0 <= target.1 .0)
            && (pos.1 >= target.0 .1)
            && (pos.1 <= target.1 .1)
        {
            return true;
        }
        if (pos.0 > target.1 .0) || (pos.1 < target.0 .1) {
            return false;
        }
    }
}

fn part1(target: ((i32, i32), (i32, i32))) -> i32 {
    let y_max = (1..=target.1 .0)
        .flat_map(|x| (target.0 .1..(target.0 .1.abs())).map(move |y| (x, y)))
        .filter(|v| intercept(target, *v))
        .map(|(_, y)| y)
        .fold(i32::MIN, |m, y| m.max(y));
    y_max * (y_max + 1) / 2
}

fn part2(target: ((i32, i32), (i32, i32))) -> usize {
    (1..=target.1 .0)
        .flat_map(|x| (target.0 .1..(target.0 .1.abs())).map(move |y| (x, y)))
        .filter(|v| intercept(target, *v))
        .count()
}

#[test]
fn test() {
    assert_eq!(part1(((20, -10), (30, -5))), 45);
    assert_eq!(part2(((20, -10), (30, -5))), 112);
}

fn main() {
    let target = ((169, -108), (206, -68));
    println!("Part 1 = {}", part1(target));
    println!("Part 2 = {}", part2(target));
}
