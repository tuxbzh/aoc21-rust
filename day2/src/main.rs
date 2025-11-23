use std::convert::TryFrom;

enum Command {
    Forward(i32),
    Down(i32),
    Up(i32),
}

impl TryFrom<&str> for Command {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut iter = value.split_ascii_whitespace();
        let cmd = iter.next().unwrap();
        let val = iter.next().unwrap().parse::<i32>().unwrap();
        match cmd {
            "forward" => Ok(Command::Forward(val)),
            "up" => Ok(Command::Up(val)),
            "down" => Ok(Command::Down(val)),
            _ => Err("Unkonwn command"),
        }
    }
}

fn part1(commands: &[Command]) -> i32 {
    let res = commands.iter().fold((0, 0), |(x, d), cmd| match cmd {
        Command::Forward(v) => (x + *v, d),
        Command::Up(v) => (x, d - v),
        Command::Down(v) => (x, d + v),
    });
    res.0 * res.1
}

fn part2(commands: &[Command]) -> i32 {
    let res = commands.iter().fold((0, 0, 0), |(x, d, a), cmd| match cmd {
        Command::Forward(v) => (x + *v, d + a * *v, a),
        Command::Up(v) => (x, d, a - *v),
        Command::Down(v) => (x, d, a + *v),
    });
    res.0 * res.1
}

fn main() {
    let input = include_str!("../input");
    let commands = input
        .lines()
        .map(|s| Command::try_from(s).unwrap())
        .collect::<Vec<_>>();

    println!("Part 1 = {}", part1(&commands));
    println!("Part 2 = {}", part2(&commands));
}
