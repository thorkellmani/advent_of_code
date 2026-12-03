use std::collections::HashMap;
use utils::read_lines;

//Problem: count tree squares in forest (equal length sides).
// However, they might be rotated!
// Hypothesis:
//  1. Loop over each character in a line
//  2. if a tree is found
//      1. save x and y coordinates in a 2d array/hashmap saved by x,y coordinates
//      2.  check all saved trees in a column left of the current one (no duplicates)
//          1. Calculate a left facing vector between the trees
//          2. Rotate the vector 90 degrees
//          3. Check if a tree is found at the location
//              1. if so, rotate again and check again
//              2. if found, you have found a square. I dont think you need to check between the final corner and the start
//
//

fn main() {
    if let Ok(lines) = read_lines("./input.txt") {
        // x -> list of y rows where trees were found
        let mut trees: HashMap<isize, Vec<isize>> = HashMap::new(); // col -> rows
        let mut square_count: usize = 0;

        for (row, line) in lines.map_while(Result::ok).enumerate() {
            for (col, plot) in line.chars().enumerate() {
                if plot == '#' {
                    //tree found, now loop through all previous tree in found tree colums to the left
                    for prev_found_tree_col in 0..col {
                        if let Some(prev_found_tree_rows) =
                            trees.get(&(prev_found_tree_col as isize))
                        {
                            //Check each tree in each row and calculate the position vector
                            for &prev_found_tree_row in prev_found_tree_rows {
                                // vector from prev tree to current tree
                                let dx = col as isize - prev_found_tree_col as isize;
                                let dy = row as isize - prev_found_tree_row;

                                // rotate 90 degrees clockwise: (dx, dy) -> (dy, -dx)
                                let corner2 = (col as isize + dy, row as isize - dx);
                                let corner3 =
                                    (prev_found_tree_col as isize + dy, prev_found_tree_row - dx);

                                //check if corner 2 and 3 contain a tree
                                // a bit manual but gets the job done
                                if let Some(corner_2_rows) = trees.get(&corner2.0) {
                                    if corner_2_rows.contains(&corner2.1) {
                                        if let Some(c3_rows) = trees.get(&corner3.0) {
                                            if c3_rows.contains(&corner3.1) {
                                                square_count += 1;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // when you find a tree at (x, y):
                    trees
                        .entry(col as isize)
                        .or_insert_with(Vec::new)
                        .push(row as isize);
                }
            }
        }

        println!("Final count: {square_count}");
    }
}
