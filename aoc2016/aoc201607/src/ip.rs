use std::collections::HashSet;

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

    pub fn get_abas(&self, abas: &mut HashSet<String>) {
        static ABA: &str = r"([a-z])([a-z])(\1)";
        let re_aba = Regex::new(ABA).unwrap();
        // Assume there's no errors as we've designed the regex,
        // and we're relatively confident of the input, so unwrap()
        // the `Result`
        let mut start = 0;
        while let Some(res) = re_aba.find_from_pos(&self.subseq, start).unwrap() {
            abas.insert(String::from(res.as_str()));
            start = res.start() + 1;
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

    fn aba_to_bab(abas: &mut HashSet<String>) {
        let mut tmp = vec![];
        for s in abas.iter() {
            let a = s.chars().nth(0).unwrap();
            let b = s.chars().nth(1).unwrap();
            let mut new = String::new();
            new.push(b);
            new.push(a);
            new.push(b);
            tmp.push(new);
        }
        abas.clear();
        for s in tmp {
            abas.insert(s);
        }
    }

    pub fn supports_ssl(&self) -> bool {
        let mut super_abas = HashSet::new();
        let mut hyper_abas = HashSet::new();

        for sub in &self.subnets {
            match sub.kind {
                SubIp7NetKind::Normal => sub.get_abas(&mut super_abas),
                SubIp7NetKind::Hypernet => sub.get_abas(&mut hyper_abas)
            }
        }
        Ip7Address::aba_to_bab(&mut hyper_abas);

        // If super_abas and hyper_abas have any common elements then we
        // support SSL.
        super_abas.intersection(&hyper_abas).count() > 0
    }
}