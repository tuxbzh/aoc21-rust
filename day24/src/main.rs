enum Op {
    Push(i32),
    Pop(i32),
}

fn solve(puzzle: &Vec<Op>) {
    let mut max: Vec<Option<i32>> = vec![None; 14];
    let mut min: Vec<Option<i32>> = vec![None; 14];
    for i in 0..max.len() {
        if max[i].is_some() {
            continue;
        }
        if let Op::Push(c) = puzzle[i] {
            let b;
            let mut d = 0;
            let mut ni = i + 1;
            loop {
                match puzzle[ni] {
                    Op::Push(_) => {
                        d += 1;
                    }
                    Op::Pop(bb) => {
                        if d == 0 {
                            b = bb;
                            break;
                        } else {
                            d -= 1;
                        }
                    }
                }
                ni += 1;
            }
            if b.abs() < c {
                max[ni] = Some(9);
                max[i] = Some(9 + b.abs() - c);
                min[i] = Some(1);
                min[ni] = Some(1 + c + b);
            } else {
                max[i] = Some(9);
                max[ni] = Some(9 + c + b);
                min[ni] = Some(1);
                min[i] = Some(1 + b.abs() - c);
            }
        } else {
            panic!();
        }
    }
    println!("{:?}", max);
    println!("{:?}", min);
}

fn main() {
    let input = include_str!("../input");
    let mut puzzle = Vec::new();
    let mut a = 0;
    let mut b = 0;
    let mut c;
    for (i, l) in input.lines().enumerate() {
        let mut s = l.split_ascii_whitespace();
        s.next();
        s.next();
        if i % 18 == 4 {
            a = s.next().unwrap().parse().unwrap();
        }
        if i % 18 == 5 {
            b = s.next().unwrap().parse().unwrap();
        }
        if i % 18 == 15 {
            c = s.next().unwrap().parse().unwrap();
            if a == 1 {
                println!("Push input+{}", c);
                puzzle.push(Op::Push(c));
            } else {
                println!("Pop if last == input - {}", b);
                puzzle.push(Op::Pop(b));
            }
        }
    }
    solve(&puzzle);
}
