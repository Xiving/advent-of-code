use crate::solutions::{*};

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
        let mut instr_count = 0;

        for line in lines {
            instr_count += find_pattern_size(line);
        }

        instr_count.to_string()
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        find_pattern_size(&lines.join("")).to_string()
    }

}

pub fn find_pattern_size(line: &String) -> usize {
    'segment: for segment_size in 1..=line.len() {
        let mut pattern: Vec<char> = Vec::new();

        for c in line[0..segment_size].chars() {
            pattern.push(c);
        }

        let mut idx = 0;
        for c in line[segment_size..line.len()].chars() {
            pattern[idx] = match (pattern[idx], c) {
                ('?', cr) => cr,
                (cl, '?') => cl,
                (cl, cr) if cl == cr => cl,
                _ => continue 'segment
            };

            idx = (idx + 1) % segment_size;
        }

        return segment_size
    }

    return 0;
}

