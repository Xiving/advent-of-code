use crate::solutions::{*};

use std::cmp;

pub struct Day03 {

}

impl Day03 {

    pub fn new_boxed() -> Box<Self> {
        Box::new(Day03 {})
    }

}

impl Day for Day03 {
    fn day_number(&self) -> u32 {
        return 3;
    }

    fn solve_part_1(&self, lines: &Vec<String>) -> String {
        let tree_map = parse_input(lines);
        let height = tree_map.len();
        let width = tree_map[0].len();
        
        let mut square_count = 0;

        for (y_1, tree_line) in tree_map[0..height - 1].iter().enumerate() {
            let height_left = height - y_1;

            for (x_1, is_tree_top_left) in tree_line[0..width - 1].iter().enumerate() {
                if !is_tree_top_left {
                    continue;
                }
                
                let width_left = width - x_1;

                for (dist, is_tree_top_right) in tree_line[x_1..x_1 + cmp::min(width_left, height_left)].iter().enumerate().skip(1) {
                    if !is_tree_top_right {
                        continue;
                    }

                    let tree_line_bottom = &tree_map[y_1 + dist];
                    
                    if tree_line_bottom[x_1] && tree_line_bottom[x_1 + dist] {
                        square_count += 1;
                    }
                }
            }
        }

        square_count.to_string()
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        let tree_map = parse_input(lines);
        let height = tree_map.len();
        let width = tree_map[0].len();

        let mut square_count = 0;

        for (y_1, tree_line) in tree_map[0..height - 1].iter().enumerate() {
            let height_left = height - y_1;

            for (x_1, is_tree_top_left) in tree_line[0..width - 1].iter().enumerate() {
                if !is_tree_top_left {
                    continue;
                }
                
                let width_left = width - x_1;
                let y_2_start = if (width_left - 1) > y_1 { 0 } else { y_1 - (width_left - 1) };
                
                for (y_2_dist, tree_line_top) in tree_map[y_2_start..=y_1].iter().rev().enumerate() {
                    for (x_2_dist, is_tree_top_right) in tree_line_top[x_1..x_1 + cmp::min(height_left, width_left - y_2_dist)].iter().enumerate().skip(1) {
                        if !is_tree_top_right {
                            continue;
                        }

                        let y_3 = y_1 + x_2_dist;
                        let x_3 = x_1 + y_2_dist;
                        let y_4 = y_3 - y_2_dist;
                        let x_4 = x_3 + x_2_dist;

                        if tree_map[y_1 + x_2_dist][x_3] && tree_map[y_4][x_4] {
                            square_count += 1;
                        }
                    }
                }
            }
        }

        square_count.to_string()
    }

}

fn parse_input(lines: &Vec<String>) -> Vec<Vec<bool>> {
    lines.iter().map(|line| line.chars().map(|c| c == '#').collect()).collect()
}

