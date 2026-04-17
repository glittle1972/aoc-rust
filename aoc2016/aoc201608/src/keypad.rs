use std::fmt;

static WIDTH: usize = 50;
static HEIGHT: usize = 6;

pub struct Keypad {
    keys: [[u16; WIDTH]; HEIGHT]
}

impl Keypad {
    pub fn new() -> Keypad {
        let k = Keypad { keys: [[0; WIDTH]; HEIGHT] };
        k
    }
    
    pub fn rect(&mut self, w: usize, h: usize) {
        println!("rect{w}x{h}");
        for row in 0..h {
            for col in 0..w {
                self.keys[row][col] = 1;
            }
        }
    }

    pub fn rotate_row(&mut self, row: usize, by: usize) {
        println!("rotate row y={row} by {by}");
        let mut tmp = [0u16; WIDTH];
        for col in 0..WIDTH {
            tmp[(col + by) % WIDTH] = self.keys[row][col];
        }
        for col in 0..WIDTH {
            self.keys[row][col] = tmp[col];
        }
    }

    pub fn rotate_col(&mut self, col: usize, by: usize) {
        println!("rotate column x={col} by {by}");
        let mut tmp = [0u16; HEIGHT];
        for row in 0..HEIGHT {
            tmp[(row + by) % HEIGHT] = self.keys[row][col];
        }
        for row in 0..HEIGHT {
            self.keys[row][col] = tmp[row];
        }
    }

    pub fn count_lit(&self) -> u16 {
        let mut count: u16 = 0;
        for row in 0..self.keys.len() {
            for col in 0..self.keys[row].len() {
                count += self.keys[row][col];
            }
        }
        count
    }
}

impl fmt::Display for Keypad {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in 0..self.keys.len() {
            for col in 0..self.keys[row].len() {
                if self.keys[row][col] == 1 {
                    write!(f, "{}", "*").unwrap();
                } else {
                    write!(f, "{}", ".").unwrap();
                }
            }
            writeln!(f, "").unwrap();
        }
        writeln!(f, "")
    }
}