use crate::solutions::{*};

use std::collections::{BTreeMap, BTreeSet};

pub struct Day07 {

}

pub enum Instr<'a> {
    Coord(&'a str, i32, i32),
    Rel(&'a str, i32, i32, &'a str),
    Step(&'a str, &'a str, &'a str)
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
        let instructions = parse_input(lines);
        
//        let mut on_solve_path = BTreeSet::new();
//        let (y, x) = instructions.resolve(&"SHOVEL".to_string(), &mut on_solve_path).unwrap();
//        format!("{},{}", y, x)

        "".to_string()
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        "Not implemented".to_string()
    }

}

fn parse_input<'a>(lines: &'a Vec<String>) -> Vec<Instr<'a>> {
    lines.iter().map(|line| 
        match line.split(' ').collect::<Vec<&str>>()[0..] {
            [variable, "is", "at", coord] => {
                let (y, x) = parse_coord(coord);
                Instr::Coord(variable, y, x)
            },
            [var_a, "is", coord, "from", var_b] => {
                let (y, x) = parse_coord(coord);
                Instr::Rel(var_a, y, x, var_b)
            },
            [var_a, "is", "between", var_b, "and", var_c] => {
                Instr::Step(var_b, var_a, var_c)
            }
            _ => panic!("Incorrect input instruction")
        }
    ).collect()
}

fn parse_coord(coord: &str) -> (i32, i32) {
    let parts = coord.split(',').collect::<Vec<&str>>();
    (parts[0].parse::<i32>().unwrap(), parts[1].parse::<i32>().unwrap())
}
