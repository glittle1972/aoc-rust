use fancy_regex::Regex;

enum SubIp7NetKind { Normal, Hypernet }

struct SubIp7Net { 
    subseq: String,
    kind: SubIp7NetKind
}

impl SubIp7Net {
    pub fn has_abba(&self) -> bool {
        static AAAA: &str = r"^.*([a-z])(\1){3}.*$";
        static ABBA: &str = r"^.*([a-z])([a-z])(\2)(\1).*$";
        let re_aaaa = Regex::new(AAAA).unwrap();
        let re_abba = Regex::new(ABBA).unwrap();
        let abba = re_abba.is_match(&self.subseq).unwrap();
        let aaaa = re_aaaa.is_match(&self.subseq).unwrap();
        if abba && !aaaa {
            true
        } else {
            false
        }
    }
}

pub struct Ip7Address {
    original: String,
    subnets: Vec<SubIp7Net>
}

impl Ip7Address {
    pub fn from(sequence: &str) -> Ip7Address {
        let mut subnets: Vec<SubIp7Net> = vec![];
        
        let mut pos = 0;
        
        let mut chars = vec![];
        while pos < sequence.len() {
            let c = sequence.chars().nth(pos).unwrap();
            if c == '[' {
                // finished parsing normal
                let subseq = chars.iter().collect::<String>();
                let n = SubIp7Net { subseq, kind: SubIp7NetKind::Normal };
                subnets.push(n);
                chars.clear();
            } else if c == ']' {
                // finished parsing hypernet
                let subseq = chars.iter().collect::<String>();
                let h = SubIp7Net { subseq, kind: SubIp7NetKind::Hypernet };
                subnets.push(h);
                chars.clear();
            } else {
                chars.push(c);
            }
            pos += 1;
        }
        let subseq = chars.iter().collect::<String>();
        let n = SubIp7Net { subseq, kind: SubIp7NetKind::Normal };
        subnets.push(n);

        Ip7Address { original: String::from(sequence), subnets }
    }

    pub fn supports_tls(&self) -> bool {
        let mut nh = (0, 0);
        
        for n in &self.subnets {
            match n.kind {
                SubIp7NetKind::Normal => {
                    if n.has_abba() {
                        println!("Normal {} has ABBA", &n.subseq);
                        nh.0 += 1;
                    }
                },
                SubIp7NetKind::Hypernet => {
                    if n.has_abba() {
                        println!("Hypernet {} has ABBA", &n.subseq);
                        nh.1 += 1;
                    }
                }
            }
        }
        
        if nh.0 > 0 && nh.1 == 0 {
            println!("{} supports TLS", &self.original);
            true
        } else {
            println!("{} does not support TLS", &self.original);
            false
        }
    }
}