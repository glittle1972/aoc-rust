use regex::Regex;

static RE_RECT: &str = "rect ([0-9]+)x([0-9]+)";
static RE_ROW: &str = "rotate row y=([0-9]+) by ([0-9]+)";
static RE_COL: &str = "rotate column x=([0-9]+) by ([0-9]+)";

pub enum Instruction {
    Rect { width: usize, height: usize },
    RotateColumn { row: usize, by: usize },
    RotateRow { col: usize, by: usize }
}

impl Instruction {
    pub fn from(string: &str) -> Instruction {

        let re_rect = Regex::new(RE_RECT).unwrap();
        let captures = re_rect.captures(string);
        match captures {
            Some(caps) => {
                let width = caps.get(1).unwrap().as_str().parse::<usize>().unwrap();
                let height = caps.get(2).unwrap().as_str().parse::<usize>().unwrap();
                return Instruction::Rect { width, height };
            },
            None => ()
        };

        let re_row = Regex::new(RE_ROW).unwrap();
        let captures = re_row.captures(string);
        match captures {
            Some(caps) => {
                let col = caps.get(1).unwrap().as_str().parse::<usize>().unwrap();
                let by = caps.get(2).unwrap().as_str().parse::<usize>().unwrap();
                return Instruction::RotateRow { col, by };
            },
            None => ()
        };

        let re_col = Regex::new(RE_COL).unwrap();
        let captures = re_col.captures(string);
        match captures {
            Some(caps) => {
                let row = caps.get(1).unwrap().as_str().parse::<usize>().unwrap();
                let by = caps.get(2).unwrap().as_str().parse::<usize>().unwrap();
                return Instruction::RotateColumn { row, by };
            },
            None => ()
        };

        Instruction::Rect { width: 3, height: 2 }
    }
}
