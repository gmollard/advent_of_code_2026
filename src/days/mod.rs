pub mod day01;

/// Common interface for one Advent of Code day.
pub trait Day {
    fn example(&self, input: &str) -> String;
    fn part_one(&self, input: &str) -> String;
    fn part_two(&self, input: &str) -> String;
}
