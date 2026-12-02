use std::fs;

fn main() {
    let result = part1("input.txt");
    println!("Result is {result:?}");
    let result2 = part2("input.txt");
    println!("Result2 is {result2:?}");
}

fn parse_file(filepath: &str) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::new();

    let ascii = fs::read_to_string(filepath)
        .expect("Could not read file");
    for b in ascii.as_bytes() {
        let s = match b {
            114 => 6,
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
fn calc_advance(cur: u8, mov: u8) -> u8 {
    let adv = (mov + 6 - cur) % 6;
    if adv == 0 { 6 } else { adv }
}

fn advance(pos: u32, mov: u8) -> u32 {
    let cur = (pos % 6 ) as u8;
    let adv = calc_advance(cur, mov);
    
    pos + (adv as u32)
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

fn part2(filepath: &str) -> u32 {
    let mut instructions = parse_file(filepath);
    
    let mut pos: u32 = 0;
    
    // sort the vector into roygbv order
    instructions.sort_by(|a, b| b.cmp(a));
    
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
    use super::part2;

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

        #[test]
    fn test2() {
        let mut tests = HashMap::new();
        tests.insert("test21.txt", 32);
        tests.insert("test22.txt", 33);
        tests.insert("test23.txt", 55);
        tests.insert("test24.txt", 103);
        for (filepath, expected) in tests {
            let result= part2(filepath);
            assert_eq!(expected, result);
        }
    }

}
