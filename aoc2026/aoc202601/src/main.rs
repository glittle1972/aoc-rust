use std::collections::HashMap;
use std::fs;

fn main() {
    let result = part1("input.txt");
    println!("Result is {result:?}");
    let result2 = part2("input.txt");
    println!("Result2 is {result2:?}");
}

fn part1(filepath: &str) -> u32 {
    let mut dict = HashMap::new();
    let contents = fs::read_to_string(filepath)
        .expect("Could not read file");

    let lines = contents.lines();
    for line in lines {
        match dict.get(&line) {
            Some(count) => { dict.insert(line, count + 1); }
            None => { dict.insert(line, 1); }
        }
    }

    let mut vec: Vec<(&&str, &u32)> = dict.iter().collect();
    vec.sort_by(|a,b| b.1.cmp(a.1));
    println!("{:?}", vec);

    let a1 = vec[0].0.parse::<u32>().unwrap();
    let a2 = vec[1].0.parse::<u32>().unwrap();
    let a3 = vec[2].0.parse::<u32>().unwrap();
    let result = a1 * a2 * a3;
    
    println!("{result}");

    return result;
}

fn part2(filepath: &str) -> u32 {
    let mut dict = HashMap::new();
    let contents = fs::read_to_string(filepath)
        .expect("Could not read file");

    let lines = contents.lines();
    for line in lines {
        match dict.get(&line) {
            Some(count) => { dict.insert(line, count + 1); }
            None => { dict.insert(line, 1); }
        }
    }

    let mut vec: Vec<(&&str, &u32)> = dict.iter().collect();
    vec.sort_by(|a,b| a.1.cmp(b.1));
    println!("{:?}", vec);

    let a1 = vec[0].0.parse::<u32>().unwrap();
    let a2 = vec[1].0.parse::<u32>().unwrap();
    let a3 = vec[2].0.parse::<u32>().unwrap();
    let result = a1 * a2 * a3;
    
    println!("{result}");

    return result;
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use super::part1;
    use super::part2;

    #[test]
    fn test1() {
        let mut tests = HashMap::new();
        tests.insert("test1.txt", 186276);
        for (filepath, expected) in tests {
            let result= part1(filepath);
            assert_eq!(expected, result);
        }
    }

    #[test]
    fn test2() {
        let mut tests = HashMap::new();
        tests.insert("test1.txt", 193050);
        for (filepath, expected) in tests {
            let result= part2(filepath);
            assert_eq!(expected, result);
        }
    }

}
