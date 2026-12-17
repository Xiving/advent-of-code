use crate::solutions::{*};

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
        let total = solve(lines, true);
        total.to_string()
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        let total = solve(lines, false);
        total.to_string()
    }

}

fn solve (lines: &Vec<String>, solve_horizontal: bool) -> u64 {
    let mut total: u64 = 0;
    let mut frame_begin = 0;
    let mut add_terms: bool = true;

    for (i, c) in lines[lines.len() - 1].chars().enumerate() {
        match c {
            '+' | '*' => {
                if i != 0 {
                    total += solve_problem(lines, frame_begin, i - 1, add_terms, solve_horizontal);
                }

                frame_begin = i;
                add_terms = c == '+';
            }
            _ => {}
        }
    }

    total += solve_problem(lines, frame_begin, lines[0].len(), add_terms, solve_horizontal);
    total
}

fn solve_problem(lines: &Vec<String>, start: usize, end: usize, add_terms: bool, solve_horizontal: bool) -> u64 {
    let mut total = if add_terms { 0 } else { 1 };

    let terms = if solve_horizontal {
        get_horizontal_terms(lines, start, end)
    } else {
        get_vertical_terms(lines, start, end)
    };
    
    for term in terms {
        if add_terms {
            total += term;
        } else {
            total *= term;
        }
    }

    total
}

fn get_horizontal_terms(lines: &Vec<String>, start: usize, end: usize) -> Vec<u64>{
    lines[0..lines.len() - 1]
        .iter()
        .map(|line| { 
            let mut string = line[start..end].to_string();
            string.retain(|c| !c.is_whitespace());
            string.parse::<u64>().unwrap()
        })
        .collect()
}

fn get_vertical_terms(lines: &Vec<String>, start: usize, end: usize) -> Vec<u64>{ 
    let mut terms: Vec<u64> = Vec::new();

    for (i, line) in lines[0..lines.len() - 1].iter().enumerate() {
        for (j, c) in line[start..end].chars().enumerate() {
            if i == 0 {
                terms.push(0);
            }


            if c != ' ' {
                terms[j] = terms[j] * 10 + c.to_digit(10).unwrap() as u64;
            }
        };
    }

    terms
}
