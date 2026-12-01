use std::{collections::HashMap, time::Instant};

use anyhow::Result;
use aoc_2026::read_input;

fn most_and_least_common(data: &str) -> (u64, u64) {
    let mut map: HashMap<&str, u32> = HashMap::new();
    for id in data.split('\n') {
        if id.is_empty() {
            continue;
        }
        map.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut top: Vec<(&str, u32)> = map.iter().map(|(&k, v)| (k, *v)).collect();
    top.sort_unstable_by_key(|e| std::cmp::Reverse(e.1));

    let most = top
        .iter()
        .take(3)
        .map(|(x, _)| {
            x.parse::<u64>()
                .unwrap_or_else(|_| panic!("{x} should be a number"))
        })
        .product::<u64>();

    let least = top
        .iter()
        .rev()
        .take(3)
        .map(|(x, _)| {
            x.parse::<u64>()
                .unwrap_or_else(|_| panic!("{x} should be a number"))
        })
        .product::<u64>();

    (most, least)
}

fn main() -> Result<()> {
    let data: String = read_input("day1.txt")
        .map(|buf| String::from_utf8(buf).expect("input needs to be valid utf8"))?;

    let timer = Instant::now();
    let (p1, p2) = most_and_least_common(&data);
    let elapsed = timer.elapsed();

    println!("Part one: {p1}\nPart two: {p2}\nExecuted in {elapsed:?}\n");
    Ok(())
}

#[cfg(test)]
mod tests {
    use anyhow::Result;

    const DATA: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part_one() -> Result<()> {
        let result = super::most_and_least_common(DATA);
        assert_eq!(result.0, 186276);

        Ok(())
    }

    #[test]
    fn part_two() -> Result<()> {
        let result = super::most_and_least_common(DATA);
        assert_eq!(result.1, 193050);

        Ok(())
    }
}
