use std::collections::HashMap;
use utils::read_lines;

//Problem: count tree squares in forest (equal length sides)
// Hypothesis:
//  1. Loop over each character in a line
//  2. if a tree is found
//      1. save x and y coordinates in a 2d array/hashmap saved by x,y coordinates
//      2. for each saved row UP in same y column in hash map
//          1. check for tree, if tree found
//              1. save length, then check for tree to the left for both y trees
//              2. if both match, we have a square!
//

fn main() {
    if let Ok(lines) = read_lines("./input.txt") {
        // x -> list of y rows where trees were found
        let mut trees: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut square_count: usize = 0;

        for (row, line) in lines.map_while(Result::ok).enumerate() {
            for (col, plot) in line.chars().enumerate() {
                if plot == '#' {
                    //tree found, now check for any previous tree in the same column, and get the side length for any valid maybe-square
                    if let Some(prev_found_rows) = trees.get(&col) {
                        for &prev_found_row in prev_found_rows {
                            // get side length
                            let side_length: usize = row - prev_found_row;
                            // if col - side is inside the grid
                            if col >= side_length {
                                if let Some(found_rows_to_left) = trees.get(&(col - side_length)) {
                                    if found_rows_to_left.contains(&row)
                                        && found_rows_to_left.contains(&prev_found_row)
                                    {
                                        square_count += 1;
                                    }
                                }
                            }
                        }
                    }

                    // when you find a tree at (x, y):
                    trees.entry(col).or_insert_with(Vec::new).push(row);
                }
            }
        }

        println!("Final count: {square_count}");
    }
}
