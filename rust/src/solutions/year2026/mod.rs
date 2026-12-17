mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;

use day01::Day01;
use day02::Day02;
use day03::Day03;
use day04::Day04;
use day05::Day05;
use day06::Day06;
use day07::Day07;
use day08::Day08;
use day09::Day09;
use day10::Day10;
use day11::Day11;
use day12::Day12;

use crate::solutions::*;

pub struct Year2026 {
    days: Vec<Box<dyn Day>>
}

impl Year2026 {

    pub fn new_boxed() -> Box<Self> {
        Box::new(
            Year2026 {
                days: vec![
                    Day01::new_boxed(),
                    Day02::new_boxed(),
                    Day03::new_boxed(),
                    Day04::new_boxed(),
                    Day05::new_boxed(),
                    Day06::new_boxed(),
                    Day07::new_boxed(),
                    Day08::new_boxed(),
                    Day09::new_boxed(),
                    Day10::new_boxed(),
                    Day11::new_boxed(),
                    Day12::new_boxed()

                ]
            }
        )
    }

}


impl Year for Year2026 {

    fn year_number(&self) -> u32 {
        return 2026;
    }

    fn get_days(&self) -> &Vec<Box<dyn Day>>{
        return &self.days
    }

}
