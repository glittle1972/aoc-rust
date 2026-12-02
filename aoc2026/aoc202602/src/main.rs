use std::fs;

fn main() {
    let result = part1("input.txt");
    println!("Result is {result:?}");
}

fn parse_file(filepath: &str) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::new();

    let ascii = fs::read_to_string(filepath)
        .expect("Could not read file");
    for b in ascii.as_bytes() {
        let s = match b {
            114 => 0,
            111 => 1,
            121 => 2,
            103 => 3,
            98 => 4,
            118 => 5,
            _ => 0
        };
        result.push(s);
    }

    result
}

/**
 * Our current instruction step is given by pos mod 6.
 * The amount to advance is (move + 6 - current) mod 6.
 * And increase to 6 if it ends up at 0.
 */
fn advance(pos: u32, mov: u8) -> u32 {
    let cur = pos % 6;
    let adv: u32 = ((mov as u32) + 6 - cur) % 6;
    let adv: u32 = if adv == 0 { 6 } else { adv};
    pos + adv
}

fn part1(filepath: &str) -> u32 {
    let instructions = parse_file(filepath);
    
    let mut pos: u32 = 0;
    
    for s in instructions {
        pos = advance(pos, s);
        println!("{pos}");
    }

    pos
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use super::part1;

    #[test]
    fn test1() {
        let mut tests = HashMap::new();
        tests.insert("test1.txt", 16);
        tests.insert("test2.txt", 11);
        tests.insert("test3.txt", 30);
        tests.insert("test4.txt", 35);
        for (filepath, expected) in tests {
            let result= part1(filepath);
            assert_eq!(expected, result);
        }
    }

}
