mod ip;

use std::fs;

use ip::Ip7Address;

fn main() {
    let result = part1("input.txt");
    println!("Result is {result}");
    let ssl_count = part2("input.txt");
    println!("SSL Result is {ssl_count}");
}

fn parse_address(string: &str) -> Ip7Address {
    let address = Ip7Address::from(string);
    address
}

fn parse_contents(contents: String, addresses: &mut Vec<Ip7Address>) {
    for line in contents.lines() {
        let address = parse_address(&line);
        addresses.push(address);
    }
}

fn part1(filepath: &str) -> usize {
    let contents = fs::read_to_string(filepath)
        .expect("Could not read file");
    
    let mut addresses = vec![];
    
    parse_contents(contents, &mut addresses);
    
    let count = addresses.iter().filter(|a| a.supports_tls()).count();

    count
}

fn part2(filepath: &str) -> usize {
    let contents = fs::read_to_string(filepath)
        .expect("Could not read file");
    
    let mut addresses = vec![];
    
    parse_contents(contents, &mut addresses);
    
    let count = addresses.iter().filter(|a| a.supports_ssl()).count();

    count
}

#[cfg(test)]
mod tests {
    use super::part1;
    use super::part2;

    #[test]
    fn test1() {
        static EXPECTED: usize = 2;
        let count = part1("test.txt");
        assert_eq!(EXPECTED, count);
    }

    #[test]
    fn test2() {
        static EXPECTED: usize = 3;
        let count = part2("test2.txt");
        assert_eq!(EXPECTED, count);
    }

}
