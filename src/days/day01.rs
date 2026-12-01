use super::Day;

pub struct Day01;

impl Day for Day01 {
    fn part_one(&self, input: &str) -> String {
        let line_count = input.lines().count();
        format!("Day 1, part 1: {line_count} input lines")
    }

    fn part_two(&self, input: &str) -> String {
        let byte_count = input.len();
        format!("Day 1, part 2: {byte_count} input bytes")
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
