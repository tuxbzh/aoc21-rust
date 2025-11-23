use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Packet {
    Literal {
        version: u64,
        value: u64,
    },
    Operator {
        version: u64,
        type_id: u64,
        length: u64,
        sub_packets: Vec<Packet>,
    },
}

impl FromStr for Packet {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let binary = s
            .trim()
            .chars()
            .map(|c| format!("{:04b}", c.to_digit(16).unwrap()))
            .collect::<String>();

        Ok(Packet::from_iter(&mut binary.chars()).0)
    }
}

impl Packet {
    fn parse_num<T: Iterator<Item = char>>(iter: &mut T, size: u64) -> u64 {
        let mut res = 0;
        for _ in 0..size {
            res <<= 1;
            res |= iter.next().unwrap().to_digit(2).unwrap() as u64;
        }
        res
    }
    fn from_iter<T: Iterator<Item = char>>(iter: &mut T) -> (Packet, u64) {
        let mut consumed_bits = 6;
        let version = Packet::parse_num(iter, 3);
        let type_id = Packet::parse_num(iter, 3);
        if type_id == 4 {
            // Literal
            let mut value = 0;
            loop {
                consumed_bits += 5;
                let group_header = iter.next().unwrap();
                let group_val = Packet::parse_num(iter, 4);
                value <<= 4;
                value |= group_val;
                if group_header == '0' {
                    break;
                }
            }
            (Packet::Literal { version, value }, consumed_bits)
        } else {
            // Operator
            let length_type_id = iter.next().unwrap();
            consumed_bits += 1;
            let mut sub_packets = Vec::new();
            if length_type_id == '1' {
                let length = Packet::parse_num(iter, 11);
                consumed_bits += 11;
                for _ in 0..length {
                    let subp = Packet::from_iter(iter);
                    sub_packets.push(subp.0);
                    consumed_bits += subp.1;
                }
                return (
                    Packet::Operator {
                        version,
                        type_id,
                        length,
                        sub_packets,
                    },
                    consumed_bits,
                );
            }
            let length = Packet::parse_num(iter, 15);
            consumed_bits += 15;
            let mut subpacket_length = 0;
            while subpacket_length < length {
                let subp = Packet::from_iter(iter);
                sub_packets.push(subp.0);
                consumed_bits += subp.1;
                subpacket_length += subp.1;
            }

            (
                Packet::Operator {
                    version,
                    type_id,
                    length,
                    sub_packets,
                },
                consumed_bits,
            )
        }
    }

    fn get_sum_of_version(&self) -> u64 {
        match self {
            Packet::Literal { version, .. } => *version,
            Packet::Operator {
                version,
                sub_packets,
                ..
            } => {
                *version
                    + sub_packets
                        .iter()
                        .map(|p| p.get_sum_of_version())
                        .sum::<u64>()
            }
        }
    }

    fn value(&self) -> u64 {
        match self {
            Packet::Literal { value, .. } => *value,
            Packet::Operator {
                type_id,
                sub_packets,
                ..
            } => match type_id {
                0 => sub_packets.iter().map(Packet::value).sum(),
                1 => sub_packets.iter().map(Packet::value).product(),
                2 => sub_packets.iter().map(Packet::value).min().unwrap(),
                3 => sub_packets.iter().map(Packet::value).max().unwrap(),
                5 => {
                    if sub_packets[0].value() > sub_packets[1].value() {
                        1
                    } else {
                        0
                    }
                }
                6 => {
                    if sub_packets[0].value() < sub_packets[1].value() {
                        1
                    } else {
                        0
                    }
                }
                7 => {
                    if sub_packets[0].value() == sub_packets[1].value() {
                        1
                    } else {
                        0
                    }
                }
                _ => unreachable!(),
            },
        }
    }
}

fn part1(top_packet: &Packet) -> u64 {
    top_packet.get_sum_of_version()
}

fn part2(top_packet: &Packet) -> u64 {
    top_packet.value()
}

fn main() {
    let input = include_str!("../input");
    let top_packet = input.parse::<Packet>().unwrap();

    println!("Part 1 = {}", part1(&top_packet));
    println!("Part 2 = {}", part2(&top_packet));
}
