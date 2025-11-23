use std::{convert::Infallible, ops::Add, str::FromStr};

#[derive(Debug, PartialEq, Clone)]
struct Number {
    l: Box<Element>,
    r: Box<Element>,
}

#[derive(Debug, PartialEq, Clone)]
enum Element {
    Number(u32),
    Pair(Number),
}

impl FromStr for Number {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Number::from_iter(&mut s.chars(), true))
    }
}

impl Number {
    fn from_iter<T: Iterator<Item = char>>(iter: &mut T, start: bool) -> Number {
        if start {
            let c = iter.next().unwrap();
            assert_eq!(c, '[');
        }
        let c = iter.next().unwrap();
        let left: Element;
        if c == '[' {
            left = Element::Pair(Number::from_iter(iter, false));
        } else {
            left = Element::Number(c.to_digit(10).unwrap());
        }
        let c = iter.next().unwrap();
        assert_eq!(c, ',');
        let c = iter.next().unwrap();
        let right: Element;
        if c == '[' {
            right = Element::Pair(Number::from_iter(iter, false));
        } else {
            right = Element::Number(c.to_digit(10).unwrap());
        }
        let c = iter.next().unwrap();
        assert_eq!(c, ']');

        Number {
            l: Box::new(left),
            r: Box::new(right),
        }
    }

    fn simple_add(l: Number, r: Number) -> Number {
        Number {
            l: Box::new(Element::Pair(l)),
            r: Box::new(Element::Pair(r)),
        }
    }

    fn explode_step(&mut self, depth: usize, prev_l_num: &mut i32) -> (bool, i32, u32, i32, u32) {
        let mut found = false;
        let mut propag_left = 0;
        let mut propag_right = 0;
        match &mut *self.l {
            Element::Pair(n) => {
                if depth < 3 {
                    let res = n.explode_step(depth + 1, prev_l_num);
                    if res.0 {
                        return res;
                    }
                } else {
                    if let (Element::Number(exp_l), Element::Number(exp_r)) = (&*n.l, &*n.r) {
                        found = true;
                        propag_left = *exp_l;
                        propag_right = *exp_r;
                    } else {
                        panic!();
                    }
                }
            }
            Element::Number(_) => {
                *prev_l_num += 1;
            }
        }

        if found {
            *self.l = Element::Number(0);
            return (
                true,
                *prev_l_num,
                propag_left,
                *prev_l_num + 2,
                propag_right,
            );
        }

        match &mut *self.r {
            Element::Pair(n) => {
                if depth < 3 {
                    let res = n.explode_step(depth + 1, prev_l_num);
                    if res.0 {
                        return res;
                    }
                } else {
                    if let (Element::Number(exp_l), Element::Number(exp_r)) = (&*n.l, &*n.r) {
                        found = true;
                        propag_left = *exp_l;
                        propag_right = *exp_r;
                    } else {
                        panic!();
                    }
                }
            }
            Element::Number(_) => {
                *prev_l_num += 1;
            }
        }

        if found {
            *self.r = Element::Number(0);
            return (
                true,
                *prev_l_num,
                propag_left,
                *prev_l_num + 2,
                propag_right,
            );
        }

        (false, -1, 0, -1, 0)
    }

    fn correct_after_explode(
        &mut self,
        prev_l_num: &mut i32,
        rep_l: i32,
        val_l: u32,
        rep_r: i32,
        val_r: u32,
    ) {
        match &mut *self.l {
            Element::Pair(n) => {
                n.correct_after_explode(prev_l_num, rep_l, val_l, rep_r, val_r);
            }
            Element::Number(n) => {
                *prev_l_num += 1;
                if *prev_l_num == rep_l {
                    *n += val_l;
                } else if *prev_l_num == rep_r {
                    *n += val_r;
                }
            }
        }

        match &mut *self.r {
            Element::Pair(n) => {
                n.correct_after_explode(prev_l_num, rep_l, val_l, rep_r, val_r);
            }
            Element::Number(n) => {
                *prev_l_num += 1;
                if *prev_l_num == rep_l {
                    *n += val_l;
                } else if *prev_l_num == rep_r {
                    *n += val_r;
                }
            }
        }
    }

    fn explode_single(&mut self) -> bool {
        let (res, rep_l, val_l, rep_r, val_r) = self.explode_step(0, &mut -1);
        if res {
            self.correct_after_explode(&mut -1, rep_l, val_l, rep_r, val_r);
        }
        res
    }

    fn explode_full(&mut self) {
        while self.explode_single() {}
    }

    fn split_step(&mut self) -> bool {
        let mut found = false;
        let mut rep_val = 0;
        match &mut *self.l {
            Element::Pair(n) => {
                let res = n.split_step();
                if res {
                    return res;
                }
            }
            Element::Number(n) => {
                if *n >= 10 {
                    found = true;
                    rep_val = *n;
                }
            }
        }

        if found {
            *self.l = Element::Pair(Number {
                l: Box::new(Element::Number(rep_val / 2)),
                r: Box::new(Element::Number((rep_val + 1) / 2)),
            });
            return true;
        }

        match &mut *self.r {
            Element::Pair(n) => {
                let res = n.split_step();
                if res {
                    return res;
                }
            }
            Element::Number(n) => {
                if *n >= 10 {
                    found = true;
                    rep_val = *n;
                }
            }
        }

        if found {
            *self.r = Element::Pair(Number {
                l: Box::new(Element::Number(rep_val / 2)),
                r: Box::new(Element::Number((rep_val + 1) / 2)),
            });
            return true;
        }

        false
    }

    fn split_full(&mut self) {
        loop {
            let res = self.split_step();
            if res {
                self.explode_full();
            } else {
                return;
            }
        }
    }

    fn reduce(&mut self) {
        self.explode_full();
        self.split_full();
    }

    fn magnitude(&self) -> u32 {
        let mag_l = match &*self.l {
            Element::Pair(n) => n.magnitude(),
            Element::Number(n) => *n,
        };
        let mag_r = match &*self.r {
            Element::Pair(n) => n.magnitude(),
            Element::Number(n) => *n,
        };
        3 * mag_l + 2 * mag_r
    }
}

impl Add for Number {
    type Output = Number;

    fn add(self, rhs: Self) -> Self::Output {
        let mut res = Number::simple_add(self, rhs);
        res.reduce();
        res
    }
}

#[test]
fn test() {
    assert_eq!(
        Number::simple_add(
            "[1,2]".parse::<Number>().unwrap(),
            "[[3,4],5]".parse::<Number>().unwrap()
        ),
        "[[1,2],[[3,4],5]]".parse::<Number>().unwrap()
    );

    // Single explode steps
    let mut n = "[[[[[9,8],1],2],3],4]".parse::<Number>().unwrap();
    n.explode_single();
    assert_eq!(n, "[[[[0,9],2],3],4]".parse::<Number>().unwrap());

    let mut n = "[7,[6,[5,[4,[3,2]]]]]".parse::<Number>().unwrap();
    n.explode_single();
    assert_eq!(n, "[7,[6,[5,[7,0]]]]".parse::<Number>().unwrap());

    let mut n = "[[6,[5,[4,[3,2]]]],1]".parse::<Number>().unwrap();
    n.explode_single();
    assert_eq!(n, "[[6,[5,[7,0]]],3]".parse::<Number>().unwrap());

    let mut n = "[[3,[2,[1,[7,3]]]],[6,[5,[4,[3,2]]]]]"
        .parse::<Number>()
        .unwrap();
    n.explode_single();
    assert_eq!(
        n,
        "[[3,[2,[8,0]]],[9,[5,[4,[3,2]]]]]"
            .parse::<Number>()
            .unwrap()
    );

    let mut n = "[[3,[2,[8,0]]],[9,[5,[4,[3,2]]]]]"
        .parse::<Number>()
        .unwrap();
    n.explode_single();
    assert_eq!(
        n,
        "[[3,[2,[8,0]]],[9,[5,[7,0]]]]".parse::<Number>().unwrap()
    );

    // Add
    let n1 = "[[[[4,3],4],4],[7,[[8,4],9]]]".parse::<Number>().unwrap();
    let n2 = "[1,1]".parse::<Number>().unwrap();
    assert_eq!(
        n1 + n2,
        "[[[[0,7],4],[[7,8],[6,0]]],[8,1]]"
            .parse::<Number>()
            .unwrap()
    );

    // Magnitude
    assert_eq!(
        "[[[[8,7],[7,7]],[[8,6],[7,7]]],[[[0,7],[6,6]],[8,7]]]"
            .parse::<Number>()
            .unwrap()
            .magnitude(),
        3488
    );
}

fn part1(nums: &[Number]) -> u32 {
    let first = nums[0].clone();
    nums.iter()
        .skip(1)
        .fold(first, |a, n| a + n.clone())
        .magnitude()
}

fn part2(nums: &[Number]) -> u32 {
    let mut res = 0;

    for i in 0..nums.len() {
        for j in 0..nums.len() {
            if i == j {
                continue;
            }
            let a = nums[i].clone() + nums[j].clone();
            res = res.max(a.magnitude());
        }
    }

    res
}

fn main() {
    let input = include_str!("../input");
    let nums = input
        .lines()
        .map(|l| l.parse::<Number>().unwrap())
        .collect::<Vec<_>>();
    println!("Part 1 = {}", part1(&nums));
    println!("Part 2 = {}", part2(&nums));
}
