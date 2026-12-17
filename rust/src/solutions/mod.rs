mod year2025;
mod year2026;

use year2025::{Year2025};
use year2026::{Year2026};

pub trait Day {

    fn day_number(&self) -> u32 {
        return 0;
    }

    fn solve_part_1(&self, _: &Vec<String>) -> String {
        return String::from("Not implemented!");
    }

    fn solve_part_2(&self, _: &Vec<String>) -> String {
        return String::from("Not implemented!");
    }

}

pub trait Year {

    fn year_number(&self) -> u32;

    fn get_days(&self) -> &Vec<Box<dyn Day>>;

}

pub fn get_years() -> Vec<Box<dyn Year>> {
    vec![
       Year2025::new_boxed(),
       Year2026::new_boxed() 
    ]
}


