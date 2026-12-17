use crate::solutions::{*};

use std::collections::{HashMap};

pub struct Day01 {
}

impl Day01 {

    pub fn new_boxed() -> Box<Self> {
        Box::new(Day01 {})
    }

}

impl Day for Day01 {

    fn day_number(&self) -> u32 {
        return 1;
    }

    fn solve_part_1(&self, lines: &Vec<String>) -> String {
        let mut id_count_map : HashMap<u32, u32> = HashMap::new();

        for line in lines {
            let id = line.parse::<u32>().unwrap(); 

            let n = id_count_map.get(&id).unwrap_or(&0) + 1;
            id_count_map.insert(id, n);
        }

        let mut id_max_1 = 0;
        let mut n_max_1 = 0;
        let mut id_max_2 = 0;
        let mut n_max_2 = 0;
        let mut id_max_3 = 0;
        let mut n_max_3 = 0;

        for (key, val) in id_count_map.iter() {
            if *val > n_max_1 {
                id_max_3 = id_max_2;
                n_max_3 = n_max_2;
                id_max_2 = id_max_1;
                n_max_2 = n_max_1;
                id_max_1 = *key;
                n_max_1 = *val;
            } else if *val > n_max_2 {
                id_max_3 = id_max_2;
                n_max_3 = n_max_2;
                id_max_2 = *key;
                n_max_2 = *val;
            } else if *val > n_max_3 {
                id_max_3 = *key;
                n_max_3 = *val;
            } 
        }

        let result = id_max_1 * id_max_2 * id_max_3; 
        result.to_string()
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        let mut id_count_map : HashMap<u32, u32> = HashMap::new();

        for line in lines {
            let id = line.parse::<u32>().unwrap(); 

            let n = id_count_map.get(&id).unwrap_or(&0) + 1;
            id_count_map.insert(id, n);
        }

        let mut id_min_1 = u32::MAX;
        let mut n_min_1 = u32::MAX;
        let mut id_min_2 = u32::MAX;
        let mut n_min_2 = u32::MAX;
        let mut id_min_3 = u32::MAX;
        let mut n_min_3 = u32::MAX;

        for (key, val) in id_count_map.iter() {
            if *val < n_min_1 {
                id_min_3 = id_min_2;
                n_min_3 = n_min_2;
                id_min_2 = id_min_1;
                n_min_2 = n_min_1;
                id_min_1 = *key;
                n_min_1 = *val;
            } else if *val < n_min_2 {
                id_min_3 = id_min_2;
                n_min_3 = n_min_2;
                id_min_2 = *key;
                n_min_2 = *val;
            } else if *val < n_min_3 {
                id_min_3 = *key;
                n_min_3 = *val;
            } 
        }

        let result = id_min_1 * id_min_2 * id_min_3; 
        result.to_string()
    }

}

