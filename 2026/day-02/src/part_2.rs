// Rules: Robot travels using colored waypoints
// red (r), orange (o), yellow (y), green (g), blue (b) and violet (v)
// Robot travels to next character in program
//
// Count total distance travelled
// Start at red
//

use std::cmp::Ordering;
use std::collections::HashMap;
use utils::read_lines;

fn main() {
    let sequence = ['o', 'y', 'g', 'b', 'v', 'r'];

    let indexes: HashMap<char, usize> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    if let Ok(lines) = read_lines("./input.txt") {
        let mut current_index: usize = 0;
        let mut rolling_total_distance: i32 = 0;

        let mut chars: Vec<char> = lines
            .map_while(Result::ok)
            .flat_map(|line| line.chars().collect::<Vec<_>>())
            .collect();

        chars.sort_by(|a, b| {
            let a_idx = sequence
                .iter()
                .position(|x| x == a)
                .expect("Invalid control input");
            let b_idx = sequence
                .iter()
                .position(|x| x == b)
                .expect("Invalid control input");

            b_idx.cmp(&a_idx)
        });

        for character in chars {
            let index = *indexes.get(&character).expect("Invalid control character");

            println!(
                "Current position is {current_index}, character {}.Next character input is {}. Total distance travelled is {rolling_total_distance}",
                sequence[current_index], sequence[index]
            );

            match index.cmp(&current_index) {
                Ordering::Less => {
                    let distance_to_end = indexes.len() - current_index;
                    rolling_total_distance += (distance_to_end + index) as i32;
                    current_index = index
                }
                Ordering::Equal => {
                    rolling_total_distance += indexes.len() as i32;
                }
                Ordering::Greater => {
                    rolling_total_distance += (index - current_index) as i32;
                    current_index = index
                }
            }
        }

        println!("{rolling_total_distance}");
    }
}
