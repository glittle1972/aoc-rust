use std::fs;

use regex::Regex;

static MARKER: &str = r"\(([0-9]+)(?:X|x)([0-9]+)\)";

fn main() {
    let result = part1("input.txt");
    println!("Result is {result}");
}

fn decompress(compressed: &str) -> String {
    let re_marker = Regex::new(MARKER).unwrap();

    let mut decompressed = String::new();
    let mut pos =0;

    while pos < compressed.len() {
        match re_marker.captures_at(compressed, pos) {
            Some(caps) => {
                // append from pos up to the marker
                let marker_start = caps.get(0).unwrap().start();
                decompressed.push_str(&compressed[pos..marker_start]);
                let marker_end = caps.get(0).unwrap().end();
                let length = caps.get(1).unwrap().as_str().parse::<usize>().unwrap();
                let times = caps.get(2).unwrap().as_str().parse::<usize>().unwrap();
                pos = marker_end + length;
                for _ in 0..times {
                    decompressed.push_str(&compressed[marker_end..pos]);
                } 
            },
            None => {
                decompressed.push_str(&compressed[pos..]);
                pos = compressed.len();
            }
        }
    }

    println!("{compressed}->{decompressed}");
    decompressed
}

fn part1(filepath: &str) -> usize {
    let compressed = fs::read_to_string(filepath)
        .expect("Could not read file");
    
    let decompressed = decompress(&compressed);

    decompressed.len()
}

#[cfg(test)]
mod tests {
    use super::decompress;

    static TESTS: [(&str, usize); 6] = [
        ("ADVENT", 6),
        ("A(1X5)BC", 7),
        ("(3X3)XYZ", 9),
        ("A(2X2)BCD(2X2)EFG", 11),
        ("(6X1)(1X3)A", 6),
        ("X(8X2)(3X3)ABCY", 18)
    ];

    #[test]
    fn test1() {
        for (compressed, expected) in TESTS {
            let decompressed = decompress(&compressed);
            assert_eq!(decompressed.len(), expected);
        }
    }
}
