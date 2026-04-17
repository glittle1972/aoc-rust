use std::collections::HashMap;
use std::fs;

use regex::Regex;

static MARKER: &str = r"\(([0-9]+)(?:X|x)([0-9]+)\)";

fn main() {
    let result = part1("input.txt");
    println!("Result is {result}");
    let result2 = part2("input.txt");
    println!("Result is {result2}");
}

fn decompress<'a>(compressed: &'a str, recursive: bool, cache: &mut HashMap<&'a str, usize>) -> usize {
    if cache.contains_key(compressed) {
        return *cache.get(compressed).unwrap();
    }

    let re_marker = Regex::new(MARKER).unwrap();

    let mut decompressed: usize = 0;
    let mut pos =0;

    while pos < compressed.len() {
        match re_marker.captures_at(compressed, pos) {
            Some(caps) => {
                // append from pos up to the marker
                let marker_start = caps.get(0).unwrap().start();
                decompressed += marker_start - pos;
                let marker_end = caps.get(0).unwrap().end();
                let length = caps.get(1).unwrap().as_str().parse::<usize>().unwrap();
                let times = caps.get(2).unwrap().as_str().parse::<usize>().unwrap();
                pos = marker_end + length;
                for _ in 0..times {
                    let deco = match recursive {
                        true => decompress(&compressed[marker_end..pos], recursive, cache),
                        false => pos - marker_end
                    };
                    decompressed += deco;
                } 
            },
            None => {
                decompressed += compressed.len() - pos;
                pos = compressed.len();
            }
        }
    }

    cache.insert(compressed, decompressed);
    println!("{compressed}->{decompressed}");
    decompressed
}

fn part1(filepath: &str) -> usize {
    let compressed = fs::read_to_string(filepath)
        .expect("Could not read file");
    
    let mut cache = HashMap::new();

    let decompressed = decompress(&compressed, false, &mut cache);

    decompressed
}

fn part2(filepath: &str) -> usize {
    let compressed = fs::read_to_string(filepath)
        .expect("Could not read file");
    
    let mut cache = HashMap::new();

    let decompressed = decompress(&compressed, true, &mut cache);

    decompressed
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use super::decompress;

    static TESTS: [(&str, usize); 6] = [
        ("ADVENT", 6),
        ("A(1X5)BC", 7),
        ("(3X3)XYZ", 9),
        ("A(2X2)BCD(2X2)EFG", 11),
        ("(6X1)(1X3)A", 6),
        ("X(8X2)(3X3)ABCY", 18)
    ];

    static TESTS2: [(&str, usize); 4] = [
        ("(3x3)XYZ", 9),
        ("X(8x2)(3x3)ABCY", 20),
        ("(27x12)(20x12)(13x14)(7x10)(1x12)A", 241920),
        ("(25x3)(3x3)ABC(2x3)XY(5x2)PQRSTX(18x9)(3x2)TWO(5x7)SEVEN", 445)
    ];
    
    #[test]
    fn test1() {
        for (compressed, expected) in TESTS {
            let mut cache = HashMap::new();
            let decompressed = decompress(&compressed, false, &mut cache);
            assert_eq!(decompressed, expected);
        }
    }

    #[test]
    fn test2() {
        for (compressed, expected) in TESTS2 {
            let mut cache = HashMap::new();
            let decompressed = decompress(&compressed, true, &mut cache);
            assert_eq!(decompressed, expected);
        }
    }
}
