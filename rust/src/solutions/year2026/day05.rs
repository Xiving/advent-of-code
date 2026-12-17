use crate::solutions::{*};

use std::collections::{BTreeSet};

pub struct Day05 {

}

impl Day05 {

    pub fn new_boxed() -> Box<Self> {
        Box::new(Day05 {})
    }

}

impl Day for Day05 {
    fn day_number(&self) -> u32 {
        return 5;
    }

    fn solve_part_1(&self, lines: &Vec<String>) -> String { 
        let funs = parse_button_funs(&lines[0]);
        let mut todo = vec![0];
        let mut new_todo = Vec::new();
        let mut done: BTreeSet<u32> = BTreeSet::new();

        for _ in 0..3 {
            for n in todo.iter() {
                done.insert(*n);

                for fun in funs.iter() {
                    let result = fun(*n);

                    if !done.contains(&result) {
                        new_todo.push(result);
                        done.insert(result);
                    }
                }
            }

            todo = new_todo;
            new_todo = Vec::new();
        }

        done.iter().sum::<u32>().to_string()
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        let funs = parse_button_funs(&lines[0]);
        let mut todo = vec![0];
        let mut new_todo = Vec::new();
        let mut done: BTreeSet<u32> = BTreeSet::new();

        while todo.len() > 0 {
            for n in todo.iter() {
                done.insert(*n);

                for fun in funs.iter() {
                    let result = fun(*n);

                    if result >= 10000 {
                        continue;
                    }

                    if !done.contains(&result) {
                        new_todo.push(result);
                        done.insert(result);
                    }
                }
            }

            todo = new_todo;
            new_todo = Vec::new();
        }

        done.iter().sum::<u32>().to_string()
    }
}

pub fn parse_button_funs(s: &String) -> Vec<Box<dyn Fn(u32) -> u32>> {
    let input: Vec<char> = s.chars().collect();
    let mut funs: Vec<Box<dyn Fn(u32) -> u32>> = Vec::new();

    let mut i_begin = 0;

    for (i, c) in input.iter().enumerate() {
        if c == &'[' {
            i_begin = i + 1;
        } else if c == &']' {
           match input[i_begin..i] {
                [d] => funs.push(Box::new(move |n: u32| n * 10 + d.to_digit(10).unwrap())),
                ['*', d] => funs.push(Box::new(move |n: u32| n * d.to_digit(10).unwrap())),
                ['/', d] => funs.push(Box::new(move |n: u32| n / d.to_digit(10).unwrap())),
                [c1, '-', '>', c2] => {
                    let d1 = c1.to_digit(10).unwrap();
                    let d2 = c2.to_digit(10).unwrap();
                    funs.push(Box::new(move |n: u32| swap_digits(n, d1, d2)))
                },
                ['b', 'k', 's', 'p'] => funs.push(Box::new(move |n: u32| n / 10)),
                ['o', 'c', 't'] => funs.push(Box::new(move |n: u32| format!("{:o}", n).parse::<u32>().unwrap())),
                _ => panic!("Help")
           }
        }
    }

    funs
}

pub fn swap_digits(input: u32, from: u32, to: u32) -> u32 {
    if input == from {
        return to;
    }

    let mut n = 1;
    let mut result = 0;

    while n < input {
        let digit = (input / n) % 10;
        result += if digit == from { to } else { digit } * n;
        n *= 10;
    }

    result
}
