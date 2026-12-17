use crate::solutions::{*};

pub struct Day07 {

}

impl Day07 {

    pub fn new_boxed() -> Box<Self> {
        Box::new(Day07 {})
    }

}

impl Day for Day07 {

    fn day_number(&self) -> u32 {
        return 7;
    }

    fn solve_part_1(&self, lines: &Vec<String>) -> String {
        let mut beam_bitmap = vec![true; lines[0].len() + 2];
        let mut split_count = 0;

        for line in lines {
            for (i, c) in line.chars().enumerate() {
                match c {
                    'S' => {
                        beam_bitmap[i + 1] = true;
                    }
                    '^' => if beam_bitmap[i + 1] {
                        beam_bitmap[i] = true;
                        beam_bitmap[i + 1] = false;
                        beam_bitmap[i + 2] = true;
                        split_count += 1;
                    }
                    _ => {}
                }
            }
        }

        split_count.to_string()
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        let mut beam_bitmap = vec![0 as u64; lines[0].len() + 2];

        for line in lines {
            for (i, c) in line.chars().enumerate() {
                match c {
                    'S' => {
                        beam_bitmap[i + 1] = 1;
                    }
                    '^' => if beam_bitmap[i + 1] > 0 {
                        beam_bitmap[i] += beam_bitmap[i + 1];
                        beam_bitmap[i + 2] += beam_bitmap[i + 1];
                        beam_bitmap[i + 1] = 0;
                    }
                    _ => {}
                }
            }
        }
        
        let mut total_count = 0;

        for count in beam_bitmap {
            total_count += count;
        }

        total_count.to_string()
    }

}


