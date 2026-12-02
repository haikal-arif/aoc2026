mod day1;
mod day2;

fn main() {
    println!(
        "day 1.1 solution : {}",
        day1::Solution::first_problem("assets/day1_1.txt")
    );

    println!(
        "day 1.2 solution : {}",
        day1::Solution::second_problem("assets/day1_1.txt")
    );

    println!(
        "day 2.1 solution : {}",
        day2::Solution::first_problem("assets/day2_1.txt")
    );

    println!(
        "day 2.2 solution : {}",
        day2::Solution::second_problem("assets/day2_1.txt")
    );
}
