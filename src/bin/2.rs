use std::time::Instant;

use anyhow::Result;
use aoc_2026::read_input;

const WAYPOINTS: &[u8] = b"roygbv";

fn part_one(program: &[u8]) -> u32 {
    let program = program.trim_ascii();
    let mut steps: u32 = 0;
    let mut repeated_waypoints = WAYPOINTS.iter().cycle();
    let mut i = 0;

    repeated_waypoints.next();
    while i < program.len() {
        loop {
            match repeated_waypoints.next() {
                Some(w) if *w == program[i] => {
                    break;
                }
                Some(_) => steps += 1,
                None => unreachable!(),
            }
        }
        steps += 1;
        i += 1;
    }
    steps
}

// At every way point in the program, search for the next waypoint that would move it the furthest.
fn part_two(program: &[u8]) -> u32 {
    let mut program = program.to_vec();
    let mut steps: usize = 0;
    let mut waypoints = WAYPOINTS.to_vec();

    waypoints.rotate_left(1);

    while !program.is_empty() {
        let (prog_idx, dist) = max_distance(&waypoints, &program);
        program.remove(prog_idx);
        steps += dist;
        waypoints.rotate_left(dist);
    }

    steps as u32
}

fn max_distance(waypoints: &[u8], program: &[u8]) -> (usize, usize) {
    let mut dist: usize = 0;
    let mut prog_idx: usize = 0;
    for (idx, p) in program.iter().enumerate() {
        if let Some(pos) = waypoints.iter().position(|e| e == p)
            && pos + 1 > dist
        {
            dist = pos + 1;
            prog_idx = idx;
        }
    }
    (prog_idx, dist)
}

fn main() -> Result<()> {
    let mut contents = read_input("day2.txt")?;
    contents = contents.trim_ascii().to_vec();

    let timer = Instant::now();
    let p1 = part_one(&contents);
    let elapsed = timer.elapsed();
    println!("Part one: {p1}\nExecuted in {elapsed:?}\n");

    let p2 = part_two(&contents);
    let elapsed = timer.elapsed();
    println!("Part two: {p2}\nExecuted in {elapsed:?}\n");
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    use crate::{part_one, part_two};

    #[test]
    fn test_part_one() -> Result<()> {
        assert_eq!(part_one(b"obbvb"), 16);
        assert_eq!(part_one(b"roygbv"), 11);
        assert_eq!(part_one(b"vbgyor"), 30);
        assert_eq!(part_one(b"vvvvvv"), 35);
        Ok(())
    }

    #[test]
    fn test_part_two() -> Result<()> {
        assert_eq!(part_two(b"rybryb"), 32);
        assert_eq!(part_two(b"vrvbvg"), 33);
        assert_eq!(part_two(b"groovyyoyo"), 55);
        assert_eq!(part_two(b"roygbvroygbvroygbv"), 103);
        Ok(())
    }
}
