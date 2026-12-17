use crate::solutions::{*};
use std::cmp::Ordering;
use std::collections::BTreeSet;

pub struct Day05 {
    
}

impl Day05 {

    pub fn new_boxed() -> Box<Self> {
        Box::new(Day05 {})
    }

}

pub struct Range {
    min: u64,
    max: u64
}

impl PartialEq for Range {

    fn eq(&self, other: &Self) -> bool {
       self.max >= other.min && other.max >= self.min
    }

}

impl Eq for Range { }

impl Ord for Range {

    fn cmp(&self, other: &Self) -> Ordering {
        if self.max < other.min {
            Ordering::Less
        } else if self.min > other.max {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }

}

impl PartialOrd for Range {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Range {
    
    fn merge(&mut self, other: &Range) {
        self.min = u64::min(self.min, other.min);
        self.max = u64::max(self.max, other.max);
    }

}

impl Day for Day05 {

    fn day_number(&self) -> u32 {
        return 5;
    }

    fn solve_part_1(&self, lines: &Vec<String>) -> String {
        let (ranges_tree, ingredient_ids) = parse_ranges_set(lines);

        let mut fresh_count = 0;

        for id in ingredient_ids {
            let id_value = id.parse::<u64>().unwrap();
            if ranges_tree.contains(&Range {min: id_value, max: id_value}) {
                fresh_count += 1; 
            }
        }

        return fresh_count.to_string();
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        let (ranges_tree, _) = parse_ranges_set(lines);

        let mut fresh_count: u64 = 0;

        for range in ranges_tree.iter() {
            fresh_count += range.max - range.min + 1;
        }

        return fresh_count.to_string();
    }

}

fn parse_ranges_set(lines: &Vec<String>) -> (BTreeSet<Range>, &[String]) {
    let mut ranges = BTreeSet::<Range>::new();
    let mut last_range_line = 0;

    for line in lines {
        if let Some(mut range) = parse_range(line) {
            last_range_line += 1;

            while let Some(matching_range) = ranges.take(&range) {
                range.merge(&matching_range);
            }

            ranges.insert(range);
        } else {
            break;
        }
    }
    
    // ignore the blank line
    (ranges, &lines[last_range_line + 1..lines.len()])
}

fn parse_range(line: &String) -> Option<Range> {
    for (i, c) in line.chars().enumerate() {
        if c == '-' {
            return Some(Range {
                min: line[0..i].parse::<u64>().unwrap(),
                max: line[i+1..line.len()].parse::<u64>().unwrap()
            })
        }
    }

    None
}

