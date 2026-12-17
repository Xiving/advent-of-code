use crate::solutions::{*};
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

pub struct Day08 {

}

impl Day08 {

    pub fn new_boxed() -> Box<Self> {
        Box::new(Day08 {})
    }

}

impl Day for Day08 {

    fn day_number(&self) -> u32 {
        return 8;
    }

    fn solve_part_1<'a>(&self, lines: &Vec<String>) -> String {
        let mut points = Vec::<Point>::new();

        for line in lines {
            points.push(Point::new(line));
        }
    
        let mut longest_segments = LongestSegments::new(1000);

        for (i, p) in points[0..points.len() - 1].iter().enumerate() {
            for q in points[i+1..points.len()].iter() {
                let segment = LineSegment::new(p, q);
                longest_segments.add(segment);
            }
        }

        let mut circuits: Vec<Circuit> = Vec::new();

        for segment in longest_segments.segments {
           let some_circuit = segment.p.circuit;

            
        }
        
        "Not implemented".to_string()
    }

    fn solve_part_2(&self, lines: &Vec<String>) -> String {
        "Not implemented".to_string()
    }
}

#[derive(Hash)]
struct Circuit {
    size: u64
}

impl Circuit {

    pub fn new() -> Self {
        Circuit {size: 0}
    }

}



#[derive(Hash)]
struct Point<'a> {
    x: u64,
    y: u64,
    z: u64,
    circuit: Option<&'a Circuit>
}

impl <'a> Point<'a> {

    pub fn new(line: &String) -> Self {
        let mut digits: [u64; 3] = [0; 3];

        for (i, digit) in line.split(',').enumerate() {
            digits[i] = digit.parse::<u64>().unwrap();
        }

        return Point {x: digits[0], y: digits[1], z: digits[2], circuit: None}
    }

    pub fn distance(&self, other: &Self) -> f64 {
        let x_delta = u64::pow(self.x.abs_diff(other.x), 2);
        let y_delta = u64::pow(self.y.abs_diff(other.y), 2);
        let z_delta = u64::pow(self.z.abs_diff(other.z), 2);
        return f64::sqrt((x_delta + y_delta + z_delta) as f64);
    }

}

impl <'a> PartialEq for Point<'a> {

    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y && self.z == other.z
    }

}

impl <'a> Eq for Point<'a> { }

impl <'a> Ord for Point<'a> {

    fn cmp(&self, other: &Self) -> Ordering {
        if self.x != other.x {
            self.x.cmp(&other.x)
        } else if self.y != other.y {
            self.y.cmp(&other.y)
        } else if self.z != other.z {
            self.z.cmp(&other.z)
        } else {
            Ordering::Equal
        }
    }

}

impl <'a> PartialOrd for Point<'a> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct LineSegment<'a> {
    p: &'a Point<'a>,
    q: &'a Point<'a>,
    dist: f64
}

impl <'a> LineSegment<'a> {
    
    fn new(p: &'a Point, q: &'a Point) -> Self {
        LineSegment { p, q, dist: p.distance(&q) }
    }

}

impl <'a> PartialEq for LineSegment<'a> {

    fn eq(&self, other: &Self) -> bool {
        self.dist == other.dist &&
        self.p.eq(&other.p) &&
        self.q.eq(&other.q)
    }

}

impl <'a> Eq for LineSegment<'a> { }

impl <'a> Ord for LineSegment<'a> {

    fn cmp(&self, other: &Self) -> Ordering {
        if self.dist != other.dist {
            self.dist.total_cmp(&other.dist)
        } else if self.p != other.p {
            self.p.cmp(&other.p)
        } else if self.q != other.q {
            self.q.cmp(&other.q)
        } else {
            Ordering::Equal
        }
    }

}

impl <'a> PartialOrd for LineSegment<'a> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct LongestSegments<'a> {
    segments: BTreeSet<LineSegment<'a>>,
    max_size: usize,
    max_dist: f64
}

impl <'a> LongestSegments<'a> {
    
    fn new(size: usize) -> Self {
        LongestSegments {
            segments: BTreeSet::new(),
            max_size: size,
            max_dist: f64::MAX
        }
    }

    fn add(&mut self, segment: LineSegment<'a>) {
        if segment.dist > self.max_dist {
            return;
        }

        self.segments.insert(segment);

        if self.segments.len() > self.max_size {
            self.segments.pop_last();
            
            if let Some(last) = self.segments.last() {
                self.max_dist = last.dist
            }
        }
    }
}

// struct Circuits<'a> {
//     circuits: HashMap<&'a Point, Rc<Vec<&'a Point>>>
// }
// 
// impl <'a> Circuits<'a> {
//     fn new() -> Self {
//         Self { circuits: HashMap::new() }
//     }
// 
//     fn add_segment(&'a mut self, segment: &'a LineSegment) {
//         self.circuits.entry(segment.p).or_insert(& Rc::new(vec![segment.p]));
//     }
// }
