fn main() {
    println!("Advent of Code 2025 - Day 1: Secret Entrance");

    let input = include_str!("../input/day01.txt");

    let part1 = solve_part1(input);
    println!("Part 1: {}", part1);

    let part2 = solve_part2(input);
    println!("Part 2: {}", part2);
}

fn solve_part1(input: &str) -> u32 {
    let mut position: i32 = 50;
    let mut zero_count: u32 = 0;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let direction = &line[0..1];
        let distance: i32 = line[1..].parse().expect("Invalid number");

        match direction {
            "L" => position -= distance,
            "R" => position += distance,
            _ => panic!("Invalid direction: {}", direction),
        }

        // Wrap around 0-99 (modulo 100)
        position = position.rem_euclid(100);

        if position == 0 {
            zero_count += 1;
        }
    }

    zero_count
}

fn solve_part2(input: &str) -> u32 {
    let mut position: i32 = 50;
    let mut zero_count: u32 = 0;

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let direction = &line[0..1];
        let distance: i32 = line[1..].parse().expect("Invalid number");

        let new_position = match direction {
            "L" => position - distance,
            "R" => position + distance,
            _ => panic!("Invalid direction: {}", direction),
        };

        // Count multiples of 100 we pass through (excluding start, including end)
        // Range is [new_position, position) when going left, or (position, new_position] when going right
        // In both cases: exclude starting position, include ending position
        let zeros_crossed = if new_position < position {
            // Going left: from position down to new_position
            // Count multiples of 100 in [new_position, position)
            let low = new_position;
            let high = position - 1; // exclude starting position
            if high < low {
                0
            } else {
                let first = (low as f64 / 100.0).ceil() as i32;
                let last = (high as f64 / 100.0).floor() as i32;
                if last >= first { (last - first + 1) as u32 } else { 0 }
            }
        } else {
            // Going right: from position up to new_position
            // Count multiples of 100 in (position, new_position]
            let low = position + 1; // exclude starting position
            let high = new_position;
            if high < low {
                0
            } else {
                let first = (low as f64 / 100.0).ceil() as i32;
                let last = (high as f64 / 100.0).floor() as i32;
                if last >= first { (last - first + 1) as u32 } else { 0 }
            }
        };

        zero_count += zeros_crossed;
        position = new_position.rem_euclid(100);
    }

    zero_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
        assert_eq!(solve_part1(input), 3);
    }

    #[test]
    fn test_example_part2() {
        let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
        assert_eq!(solve_part2(input), 6);
    }

    #[test]
    fn test_r1000() {
        // From position 50, R1000 should pass through 0 ten times (100, 200, ..., 1000)
        let input = "R1000";
        assert_eq!(solve_part2(input), 10);
    }

    #[test]
    fn test_start_at_zero() {
        // L50 puts us at 0, then R1 should NOT count the starting 0, just end at 1
        // Then L1 should count passing through 0 once
        let input = "L50\nR1\nL1";
        // L50: 50->0, passes through 0 once (ends at 0)
        // R1: 0->1, no zeros (we exclude starting position)
        // L1: 1->0, passes through 0 once
        assert_eq!(solve_part2(input), 2);
    }
}
