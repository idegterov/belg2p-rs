use belg2p::dictionary::{Dictionary, Kind};
use std::{fs::File, io::BufReader};

#[test]
#[ignore = "requires upstream dictionary export; mandatory in CI"]
fn all_exported_entries_round_trip() {
    let path = std::env::var("BELG2P_DICTIONARY").expect("BELG2P_DICTIONARY");
    let d = Dictionary::from_reader(BufReader::new(File::open(&path).unwrap())).unwrap();
    let mut counts = [0; 4];
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let row: Vec<_> = line.split('\t').collect();
        let kind = match row[0] { "prefix"=>Kind::Prefix, "change"=>Kind::Change,
            "phonetic"=>Kind::Phonetic, "ka"=>Kind::Ka, _=>panic!("invalid kind") };
        assert_eq!(d.get(kind, row[1]), Some(row[2]), "{}", row[1]);
        counts[kind as usize] += 1;
    }
    for kind in [Kind::Prefix, Kind::Change, Kind::Phonetic, Kind::Ka] {
        assert!(counts[kind as usize] > 0);
        assert_eq!(d.len(kind), counts[kind as usize]);
    }
    println!("dictionary counts: {:?}", counts);
}
