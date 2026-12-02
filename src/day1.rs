use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug)]
pub struct Solution {}

impl Solution {
    pub fn first_problem(filepath: &str) -> i32 {
        // read the assets file
        let file = File::open(filepath).expect("File day1_1.txt should be here");
        let reader = BufReader::new(file);
        let mut registry = HashMap::new();

        // build the map
        let mut iter = reader.lines();
        while let Some(Ok(line)) = iter.next() {
            if let Ok(key) = line.parse() {
                let count = registry.entry(key).or_insert(0);
                *count += 1;
            }
        }
        // convert into vector
        let mut id_occurence: Vec<(i32, i32)> = registry.into_iter().collect();

        // sort by number
        id_occurence.sort_unstable_by(|a, b| b.1.cmp(&a.1));

        // do the multiplication
        let mut res = 1;
        for elem in &id_occurence[..3] {
            res = res * elem.0;
        }
        return res;
    }

    pub fn second_problem(filepath: &str) -> i32 {
        let file = File::open(filepath).expect("File day1_1.txt should be here");
        let reader = BufReader::new(file);
        let mut registry = HashMap::new();

        // build the map
        let mut iter = reader.lines();
        while let Some(Ok(line)) = iter.next() {
            if let Ok(key) = line.parse() {
                let count = registry.entry(key).or_insert(0);
                *count += 1;
            }
        }
        // convert into vector
        let mut id_occurence: Vec<(i32, i32)> = registry.into_iter().collect();

        // sort by number
        id_occurence.sort_unstable_by(|a, b| a.1.cmp(&b.1));

        // do the multiplication
        let mut res = 1;
        for elem in &id_occurence[..3] {
            res = res * elem.0;
        }
        return res;
    }
}
