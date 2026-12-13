//! Portable dictionary exported from the four upstream CFSA2 automata.
use std::{collections::BTreeMap, io::{self, BufRead}};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Prefix, Change, Phonetic, Ka }
impl Kind {
    fn parse(s: &str) -> Option<Self> {
        match s { "prefix" => Some(Self::Prefix), "change" => Some(Self::Change),
            "phonetic" => Some(Self::Phonetic), "ka" => Some(Self::Ka), _ => None }
    }
    fn index(self) -> usize { self as usize }
}

#[derive(Default, Debug)]
pub struct Dictionary { maps: [BTreeMap<String, String>; 4] }
impl Dictionary {
    pub fn from_reader(reader: impl BufRead) -> io::Result<Self> {
        let mut result = Self::default();
        for (i, line) in reader.lines().enumerate() {
            let line = line?;
            let fields: Vec<_> = line.split('\t').collect();
            let invalid = || io::Error::new(io::ErrorKind::InvalidData, format!("invalid dictionary row {}", i + 1));
            if fields.len() != 3 || fields[1].is_empty() { return Err(invalid()); }
            let kind = Kind::parse(fields[0]).ok_or_else(invalid)?;
            if result.maps[kind.index()].insert(fields[1].to_owned(), fields[2].to_owned()).is_some() {
                return Err(io::Error::new(io::ErrorKind::InvalidData, format!("duplicate dictionary key at row {}", i+1)));
            }
        }
        Ok(result)
    }
    pub fn get(&self, kind: Kind, word: &str) -> Option<&str> {
        self.maps[kind.index()].get(word).map(String::as_str)
    }
    pub fn has_ka(&self, word: &str) -> bool { self.get(Kind::Ka, word).is_some() }
    pub fn len(&self, kind: Kind) -> usize { self.maps[kind.index()].len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn exact_stressed_keys_and_empty_values() {
        let d = Dictionary::from_reader("phonetic\tза́мак\tˈzamak\nphonetic\tзама́к\tzaˈmak\nka\tру́чка\t\n".as_bytes()).unwrap();
        assert_eq!(d.get(Kind::Phonetic, "за́мак"), Some("ˈzamak"));
        assert_eq!(d.get(Kind::Phonetic, "зама́к"), Some("zaˈmak"));
        assert_eq!(d.get(Kind::Phonetic, "замак"), None);
        assert!(d.has_ka("ру́чка"));
        assert!(!d.has_ka("ручка"));
    }
    #[test] fn rejects_corruption() {
        for s in ["wrong\tа\tб", "prefix\t\tб", "ka\tа\t\nka\tа\t", "ka\tа"] {
            assert!(Dictionary::from_reader(s.as_bytes()).is_err());
        }
    }
}
