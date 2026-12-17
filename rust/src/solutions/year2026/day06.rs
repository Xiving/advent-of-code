use crate::solutions::{*};

use std::collections::{BTreeMap};

pub struct Day06 {

}

impl Day06 {

    pub fn new_boxed() -> Box<Self> {
        Box::new(Day06 {})
    }

}

impl Day for Day06 {
    fn day_number(&self) -> u32 {
        return 6;
    }

    fn solve_part_1(&self, lines: &Vec<String>) -> String {
        let map = parse_input(lines);    
        let size = usize::isqrt(map.len());
        let matrix = align_in_matrix(&map, size);
        matrix[size / 2][size / 2].to_string()
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        let map = parse_input(lines);    
        let size = usize::isqrt(map.len());
        let matrix = align_in_matrix(&map, size);

        let mut c1 = (0, 0);
        let mut c2 = (0, 0);
        let mut c3 = (0, 0);
        let mut c2026 = (0, 0);

        for (y, row) in matrix.iter().enumerate() {
            for (x, el) in row.iter().enumerate() {
                if *el == 1 {
                    c1 = (y, x);
                } else if *el == 2 {
                    c2 = (y, x);
                } else if *el == 3 {
                    c3 = (y, x);
                } else if *el == 2026 {
                    c2026 = (y, x);
                }
            }
        }

        let mut v1: (usize, usize) = (47, 30);
        let mut v2: (usize, usize) = (29, 59);
        let mut v3: (usize, usize) = (56, 35);

        let swap = usize::abs_diff(v1.0, v2.0) != usize::abs_diff(c1.0, c2.0) 
            || usize::abs_diff(v1.0, v3.0) != usize::abs_diff(c1.0, c3.0) 
            || usize::abs_diff(v2.0, v3.0) != usize::abs_diff(c2.0, c3.0);

        if swap {
            v1 = (v1.1, v1.0);
            v2 = (v2.1, v2.0);
            v3 = (v3.1, v3.0);
        }

        let y_dir_aligned = (c1.0 <= c2.0) == (v1.0 < v2.0) || (c1.0 <= c3.0) == (v1.0 < v3.0) || (c2.0 <= c3.0) == (v2.0 < v3.0);
        let x_dir_aligned = (c1.1 <= c2.1) == (v1.1 < v2.1) || (c1.1 <= c3.1) == (v1.1 < v3.1) || (c2.1 <= c3.1) == (v2.1 < v3.1);

        let y_offset = i32::abs_diff(c1.0 as i32, v1.0 as i32 * if y_dir_aligned { 1 } else { -1 });
        let x_offset = i32::abs_diff(c1.1 as i32, v1.1 as i32 * if x_dir_aligned { 1 } else { -1 });

        let y = (c2026.0 as i32 * if y_dir_aligned { 1 } else { -1 }) + y_offset as i32;
        let x = (c2026.1 as i32 * if x_dir_aligned { 1 } else { -1 }) + x_offset as i32;

        let result = if swap { (x, y) } else { (y, x) };

        format!("{},{}", result.0, result.1)
    }

}

fn parse_input(lines: &Vec<String>) -> BTreeMap<u32, Vec<u32>> {
    let mut map: BTreeMap<u32,Vec<u32>> = BTreeMap::new();
    let mut reverse_nexts = Vec::new();

    for line in lines {
        let mut id = 0;
        let mut next_ids = Vec::new();
        let mut digit_start = 0;

        for (i, c) in line.chars().enumerate() {
            match c {
                '-' => {
                    id = line[digit_start..i].parse::<u32>().unwrap();
                    digit_start = i + 1;
                },
                ',' => {
                    let next = line[digit_start..i].parse::<u32>().unwrap();
                    next_ids.push(next);
                    reverse_nexts.push((next, id));
                    digit_start = i + 1;
                },
                _ => continue
            }
        }

        let next = line[digit_start..].parse::<u32>().unwrap();
        next_ids.push(next);
        reverse_nexts.push((next, id));
        map.insert(id, next_ids);
    }

    for (next, id) in reverse_nexts {
        if let Some(ids) = map.get_mut(&next) {
            ids.push(id);
        } else {
            map.insert(next, vec![id]);
        }
    }

    map
}

fn align_in_matrix(map: &BTreeMap<u32, Vec<u32>>, size: usize) -> Vec<Vec<u32>> {
    let edge = find_edge(map);
    let mut mat = vec![edge];
        
    for y in 1..size {
        let row_top = &mat[y - 1];
        let mut row = Vec::new();
       
        for x in 0..size {
            let mut ignore = Vec::new();

            if x > 0 {
                ignore.push(row_top[x - 1]);
            }

            if x < size - 1 {
                ignore.push(row_top[x + 1]);
            }

            if y > 1 {
                ignore.push(mat[y - 2][x]);
            }

            row.push(find_in(map.get(&mat[y - 1][x]).unwrap(), &ignore)); 
        }

        mat.push(row);
    }

    mat
}

fn find_in(elements: &Vec<u32>, filter_out: &Vec<u32>) -> u32 {
    'el: for el in elements {
        for ignore in filter_out {
            if el == ignore {
                continue 'el;
            }
        }

        return *el;
    }

    panic!("Not element found");
}

fn find_edge(map: &BTreeMap<u32, Vec<u32>>) -> Vec<u32> {
    let mut prev = find_corner(map);
    let mut cur = map.get(&prev).unwrap()[0];
    let mut cur_next = map.get(&cur).unwrap();
    
    let mut edge = vec![prev, cur];

    'cur_next: while cur_next.len() == 3 {
        for next in cur_next {

            if *next == prev {
                continue;
            }

            let next_next = map.get(next).unwrap();

            if next_next.len() <= 3 {
                prev = cur;
                cur = *next;
                cur_next = next_next;
                edge.push(cur);
                continue 'cur_next;
            }
        }
    }

    edge
}

fn find_corner(map: &BTreeMap<u32, Vec<u32>>) -> u32 {
    for (key, values) in map {
        if values.len() == 2 {
            return *key;
        }
    }

    0
}
