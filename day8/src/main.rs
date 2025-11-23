#[macro_use]
extern crate lazy_static;
use std::{str::FromStr, collections::HashMap};

lazy_static! {
    static ref DECODE: HashMap<&'static str, char> = {
        let mut m = HashMap::new();
        m.insert("abcefg", '0');
        m.insert("cf", '1');
        m.insert("acdeg", '2');
        m.insert("acdfg", '3');
        m.insert("bcdf", '4');
        m.insert("abdfg", '5');
        m.insert("abdefg", '6');
        m.insert("acf", '7');
        m.insert("abcdefg", '8');
        m.insert("abcdfg", '9');
        m
    };
}

#[derive(Debug)]
struct Entry {
    patterns: Vec<String>,
    output: Vec<String>,
}

impl FromStr for Entry {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut split = s.split('|');
        Ok(Entry {
            patterns: split.next().unwrap().trim().split_ascii_whitespace().map(|v| v.to_owned()).collect(),
            output: split.next().unwrap().trim().split_ascii_whitespace().map(|v| v.to_owned()).collect(),
        })
    }
}

impl Entry {
    fn find_segments(&self) -> HashMap<char, char> {
        let mut seg_count = HashMap::new();
        let mut correct_seg = HashMap::new();
        for pattern in self.patterns.iter() {
            for c in pattern.chars() {
                let entry = seg_count.entry(c).or_insert(0usize);
                *entry += 1;
            }
        }

        // Identify segment by unique count (segment e appears 4 times in digits 0..9, b 6 and f 9)
        for (c, count) in seg_count.iter() {
            if *count == 4 {
                correct_seg.insert(*c, 'e');
            }
            if *count == 6 {
                correct_seg.insert(*c, 'b');
            }
            if *count == 9 {
                correct_seg.insert(*c, 'f');
            }
        }

        // Identify segment c by number 1 (segments c & f, f has been identify previously)
        'ext: for pattern in self.patterns.iter() {
            if pattern.len() == 2 {
                for c in pattern.chars() {
                    if !correct_seg.contains_key(&c) {
                        correct_seg.insert(c, 'c');
                        break 'ext;
                    }
                }
            }
        }

        // Identify segment d by number 4 (segments b, c, d & f)
        'ext2: for pattern in self.patterns.iter() {
            if pattern.len() == 4 {
                for c in pattern.chars() {
                    if !correct_seg.contains_key(&c) {
                        correct_seg.insert(c, 'd');
                        break 'ext2;
                    }
                }
            }
        }

        // Identify segment a (count 8, the only other 8 is c identified above) & g (7)
        for (c, count) in seg_count.iter() {
            if *count == 8 && !correct_seg.contains_key(c) {
                correct_seg.insert(*c, 'a');
            }
            if *count == 7 && !correct_seg.contains_key(c) {
                correct_seg.insert(*c, 'g');
            }
        }

        correct_seg
    }

    fn correct(s: &str, table: &HashMap<char, char>) -> String {
        let mut ns = s.chars().map(|c| *table.get(&c).unwrap()).collect::<Vec<_>>();
        ns.sort_unstable();
        String::from_iter(ns)
    }

    fn decode(&self) -> usize {
        let correct_table = self.find_segments();
        let s: String = self.output.iter().map(|o| Entry::correct(o, &correct_table)).map(|o| *DECODE.get(&o.as_str()).unwrap()).collect();
        s.parse::<usize>().unwrap()
    }
}

fn part1(entries: &[Entry]) -> usize {
    entries.iter().map(|e| e.output.iter().filter(|o| (o.len() == 2) || (o.len() == 3) || (o.len() == 4) || (o.len() == 7)).count()).sum()
}

fn part2(entries: &[Entry]) -> usize {
    entries.iter().map(|e| e.decode()).sum()
}

fn main() {
    let input = include_str!("../input");
    let entries = input.lines().map(|l| l.parse::<Entry>().unwrap()).collect::<Vec<_>>();
    println!("Part 1 = {}", part1(&entries));
    println!("Part 2 = {}", part2(&entries));
}
