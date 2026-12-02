use std::fs;

#[derive(Debug)]
pub struct Solution {}

impl Solution {
    pub fn first_problem(filepath: &str) -> i32 {
        let content = fs::read_to_string(filepath).expect("day2_1.txt should be here");
        // robot position is roygbv
        // we can map this into number 0-5
        // start with travel distance 0, position 0;
        let mut travel_distance = 0;
        let mut current_position = 0;
        // read the next waypoint after mapped to number
        for waypoint in content.trim().chars() {
            let next_waypoint =
                Self::waypoint_mapper(waypoint).expect("the file should not contain invalid value");
            if next_waypoint > current_position {
                travel_distance += next_waypoint - current_position;
            } else {
                travel_distance += 6 - (current_position - next_waypoint);
            }
            current_position = next_waypoint;
        }
        // if waypoint > position, distance traveled += waypoint-position
        // else distance traveled += 6 - (position-waypoint)
        travel_distance
    }

    fn waypoint_mapper(c: char) -> Result<i32, String> {
        let position = match c {
            'r' => Ok(0),
            'o' => Ok(1),
            'y' => Ok(2),
            'g' => Ok(3),
            'b' => Ok(4),
            'v' => Ok(5),
            other => Err(format!("Invalid value: {}", other)),
        };
        position
    }

    pub fn second_problem(filepath: &str) -> i32 {
        let content = fs::read_to_string(filepath).expect("day2_1.txt should be here");
        // the rearranged should be r -> v -> b -> g -> y -> o
        // count how many occurence of each
        let mut occurences = [0, 0, 0, 0, 0, 0];
        let mut current_position = 6;
        let mut travel_distance = 0;
        for waypoint in content.trim().chars() {
            let idx = Self::waypoint_mapper(waypoint).unwrap() as usize;
            occurences[idx] += 1;
        }
        travel_distance += 6 * occurences[0];
        for (position, occurence) in occurences.iter().enumerate().rev() {
            if position == 0 {
                break;
            }
            if *occurence <= 0 {
                continue;
            }
            travel_distance += 6 * (occurence - 1) + (6 - (current_position - position as i32));
            current_position = position as i32;
        }

        travel_distance
    }
}
