mod instruction;
mod keypad;

use std::fs;

use instruction::Instruction;
use keypad::Keypad;



fn main() {
    let result = part1("input.txt");
    println!("Result is {result}");
}

fn parse_contents(contents: String, instructions: &mut Vec<Instruction>) {
    for line in contents.lines() {
        let instruction = Instruction::from(line);
        instructions.push(instruction);
    }
}

fn part1(filepath: &str) -> u16 {
    let contents = fs::read_to_string(filepath)
        .expect("Could not read file");
    
    let mut instructions = vec![];
    
    parse_contents(contents, &mut instructions);
    
    let mut keypad = Keypad::new();
    
    for instruction in instructions {
        match instruction {
            Instruction::Rect { width, height } => keypad.rect(width, height),
            Instruction::RotateColumn { row, by } => keypad.rotate_col(row, by),
            Instruction::RotateRow { col, by } => keypad.rotate_row(col, by)
        }
        println!("{keypad}");
    }

    keypad.count_lit()
}

#[cfg(test)]
mod tests {
    use crate::keypad::Keypad;
//    use super::part1;

    #[test]
    fn test0() {
        let mut k = Keypad::new();
        k.rect(3, 2);
        println!("{}", k);
        k.rotate_col(1, 1);
        println!("{}", k);
        k.rotate_row(0, 4);
        println!("{}", k);
        k.rotate_col(1, 1);
        println!("{}", k);
        k.rotate_col(1, 3);
        println!("{}", k);
        assert_eq!(6, k.count_lit());
    }

/*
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
*/
}
