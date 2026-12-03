use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() {
    println!("Starting Advent of Code Day 1 Puzzle 01");
    if let Ok(lines) = read_lines("./input.txt") {
        let mut counts: HashMap<i16, i16> = HashMap::new();

        for line in lines.map_while(Result::ok) {
            let number_id: i16 = line.trim().parse().expect("Invalid number input");

            *counts.entry(number_id).or_insert(0) += 1
        }

        let mut values: Vec<_> = counts.into_iter().collect();
        values.sort_by(|a, b| b.1.cmp(&a.1));
        values.truncate(3);

        let ble = values.iter().copied();

        for b in ble {
            println!("value {} and {}", b.0, b.1);
        }

        let total: i32 = values.iter().fold(1, |acc, x| acc * (x.0 as i32));

        println!("Total value {total}");
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

//contraptions, gizmos and apparatuses
