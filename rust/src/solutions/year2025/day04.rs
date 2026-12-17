use crate::solutions::{*};
use std::collections::{VecDeque};

pub struct Day04 {
    
}

impl Day04 {

    pub fn new_boxed() -> Box<Self> {
        Box::new(Day04 {})
    }

}

impl Day for Day04 {

    fn day_number(&self) -> u32 {
        return 4;
    }

    fn solve_part_1(&self, lines: &Vec<String>) -> String {
        let level = parse_level(lines); 
        let (removed, _) = remove_accessible_and_count_rest(level);
        return removed.len().to_string();
    }


    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        let level = parse_level(lines); 
        let (mut removed, mut neighbour_count) = remove_accessible_and_count_rest(level);
        let mut accessible: u64 = 0;

        while let Some((y, x)) = removed.pop_front() {
            accessible += 1;

            for y_neighbour in y.checked_sub(1).unwrap_or(0)..usize::min(neighbour_count.len(), y + 2) {
                for x_neighbour in x.checked_sub(1).unwrap_or(0)..usize::min(neighbour_count.len(), x + 2) {
                    let count = neighbour_count[y_neighbour][x_neighbour];

                    if count == 0 {
                        continue;
                    }

                    if count < 6 {
                        neighbour_count[y_neighbour][x_neighbour] = 0;
                        removed.push_front((y_neighbour, x_neighbour));
                    } else {
                        neighbour_count[y_neighbour][x_neighbour] -= 1;
                    }
                }   
            }
        }

        return accessible.to_string();
    }

}

fn remove_accessible_and_count_rest(level: Vec<Vec<bool>>) -> (VecDeque<(usize, usize)>, Vec<Vec<u8>>) {
    let mut removed = VecDeque::new();
    let mut neighbour_count: Vec<Vec<u8>> = Vec::new();

    for y in 0..level.len() {
        let mut row: Vec<u8> = Vec::new();

        for x in 0..level[y].len() {
            if !level[y][x] {
                row.push(0);
                continue;
            }

            let mut count: u8 = 0;

            for y_frame in y.checked_sub(1).unwrap_or(0)..usize::min(level.len(), y + 2) {
                for x_frame in x.checked_sub(1).unwrap_or(0)..usize::min(level.len(), x + 2) {
                    if level[y_frame][x_frame] {
                        count += 1;
                    }
                }   
            }

            if count <= 4 {
                row.push(0);
                removed.push_back((y, x));
            } else {
                row.push(count); 
            }
        }

        neighbour_count.push(row);
    }
    
    (removed, neighbour_count)
}

fn parse_level(lines: &Vec<String>) -> Vec<Vec<bool>> {
    lines.iter()
        .map(|line| line.chars().map(|c| c == '@').collect())
        .collect() 
}

