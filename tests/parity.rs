use belg2p::{dictionary::Dictionary,engine::Engine};
use std::{fs::File,io::{BufRead,BufReader,Write}};
#[test]
#[ignore="requires generated Java oracle; mandatory in CI"]
fn exact_ipa(){
 let d=std::env::var("BELG2P_DICTIONARY").unwrap();
 let oracle=std::env::var("BELG2P_ORACLE").unwrap();
 let engine=Engine::new(Dictionary::from_reader(BufReader::new(File::open(d).unwrap())).unwrap()).unwrap();
 let mut report=File::create("generated/parity-diff.tsv").unwrap();
 let(mut total,mut mismatches)=(0,0);
 for line in BufReader::new(File::open(oracle).unwrap()).lines(){
    let line=line.unwrap();
    let(input,expected)=line.split_once('\t').unwrap();
    total+=1;
    let result=engine.words(&input.split_whitespace().collect::<Vec<_>>());
    if !matches!(&result,Ok(s) if s==expected){
       mismatches+=1;
       let actual=result.unwrap_or_else(|e|format!("ERROR: {e}"));
       writeln!(report,"{input}\t{expected}\t{actual}").unwrap();
       if mismatches<=10{println!("DIFF {input}: expected {expected:?}; actual {actual:?}");}
    }
 }
 println!("exact IPA parity: {}/{}; mismatches {}",total-mismatches,total,mismatches);
 assert!(total>0);
 assert_eq!(mismatches,0,"exact IPA parity failed");
}

#[test]
#[ignore="requires generated Java sentence oracle; mandatory in CI"]
fn exact_sentences(){
 let d=std::env::var("BELG2P_DICTIONARY").unwrap();
 let oracle=std::env::var("BELG2P_SENTENCES").unwrap();
 let engine=Engine::new(Dictionary::from_reader(BufReader::new(File::open(d).unwrap())).unwrap()).unwrap();
 let mut report=File::create("generated/sentence-diff.tsv").unwrap();
 let(mut total,mut mismatches)=(0,0);
 for line in BufReader::new(File::open(oracle).unwrap()).lines(){
    let line=line.unwrap();
    let(input,expected)=line.split_once('\t').unwrap();
    total+=1;
    let result=engine.text(input);
    if !matches!(&result,Ok(s) if s==expected){
       mismatches+=1;
       let actual=result.unwrap_or_else(|e|format!("ERROR: {e}"));
       writeln!(report,"{input}\t{expected}\t{actual}").unwrap();
       if mismatches<=10{println!("DIFF {input:?}: expected {expected:?}; actual {actual:?}");}
    }
 }
 println!("exact sentence IPA parity: {}/{}; mismatches {}",total-mismatches,total,mismatches);
 assert!(total>0);
 assert_eq!(mismatches,0,"exact sentence IPA parity failed");
}
