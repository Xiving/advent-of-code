use crate::solutions::{*};

pub struct Day02 {

}

const PATTERN: &str = "roygbv";

impl Day02 {

    pub fn new_boxed() -> Box<Self> {
        Box::new(Day02 {})
    }

}

impl Day for Day02 {
    fn day_number(&self) -> u32 {
        return 2;
    }

    fn solve_part_1(&self, lines: &Vec<String>) -> String {
        let mut cur_idx = 0;
        let mut total_dist = 0;

        for c in lines[0].chars() {
            let idx = PATTERN.find(c).unwrap();

            if cur_idx < idx {
                total_dist += idx - cur_idx;
            } else {
                total_dist += (idx + 6) - cur_idx;
            }

            cur_idx = idx;
        }

        total_dist.to_string()
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        let mut c_count = [0; 6];

        for c in lines[0].chars() {
            let idx = PATTERN.find(c).unwrap();
            c_count[idx] += 1;
        }

        let mut total_dist = 0;
        total_dist += c_count[0] * 6;
        total_dist += c_count[5] * 6 - 1;
        total_dist += c_count[4] * 6 - 1;
        total_dist += c_count[3] * 6 - 1;
        total_dist += c_count[2] * 6 - 1;
        total_dist += c_count[1] * 6 - 1;
        total_dist.to_string()
    }

}
