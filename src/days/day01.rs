use std::collections::HashMap;

use super::Day;

pub struct Day01;

fn count_occurrences(input: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();

    for line in input.lines() {
        *counts.entry(line).or_insert(0) += 1;
    }

    counts
}

fn top_n_occurrences<'a>(counts: &HashMap<&'a str, usize>, n: usize) -> Vec<&'a str> {
    let mut occurrences: Vec<(&'a str, usize)> =
        counts.iter().map(|(&line, &count)| (line, count)).collect();
    occurrences.sort_by(|a, b| b.1.cmp(&a.1)); // Sort by count in descending order
    occurrences
        .into_iter()
        .take(n)
        .map(|(key, _)| key)
        .collect()
}

fn  last_n_occurrences<'a>(counts: &HashMap<&'a str, usize>, n: usize) -> Vec<&'a str> {
    let mut occurrences: Vec<(&'a str, usize)> =
        counts.iter().map(|(&line, &count)| (line, count)).collect();
    occurrences.sort_by(|a, b| a.1.cmp(&b.1)); // Sort by count in descending order
    occurrences
        .into_iter()
        .take(n)
        .map(|(key, _)| key)
        .collect()
}



impl Day for Day01 {
    fn example(&self, input: &str) -> String {
        // let line_count = input.lines().count();
        // format!("Day 1, example: {line_count} input lines")
        let lines: Vec<&str> = input.lines().collect();
        let occ_count = count_occurrences(input);
        let top_occurrences = top_n_occurrences(&occ_count, 3);
        let numbers: Vec<i32> = top_occurrences
            .iter()
            .map(|key| {
                key.parse::<i32>()
                    .expect("top occurrence keys should be integers")
            })
            .collect();
        let product: i32 = numbers.into_iter().product();
        product.to_string()
    }

    fn part_one(&self, input: &str) -> String {
        let lines: Vec<&str> = input.lines().collect();
        let occ_count = count_occurrences(input);
        let top_occurrences = top_n_occurrences(&occ_count, 3);
        let numbers: Vec<i32> = top_occurrences
            .iter()
            .map(|key| {
                key.parse::<i32>()
                    .expect("top occurrence keys should be integers")
            })
            .collect();
        let product: i32 = numbers.into_iter().product();
        product.to_string()
    }

    fn part_two(&self, input: &str) -> String {
        let occ_count = count_occurrences(input);
        let top_occurrences = last_n_occurrences(&occ_count, 3);
        let numbers: Vec<i32> = top_occurrences
            .iter()
            .map(|key| {
                key.parse::<i32>()
                    .expect("top occurrence keys should be integers")
            })
            .collect();
        let product: i32 = numbers.into_iter().product();
        product.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_lines() {
        let answer = Day01.part_one("alpha\nbeta\n");
        assert_eq!(answer, "Day 1, part 1: 2 input lines");
    }

    #[test]
    fn counts_bytes() {
        let answer = Day01.part_two("abc");
        assert_eq!(answer, "Day 1, part 2: 3 input bytes");
    }
}
