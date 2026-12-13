use belg2p::{dictionary::Dictionary,engine::Engine};
use std::{fs::File,io::{self,BufRead,BufReader,Write}};
fn main()->Result<(),Box<dyn std::error::Error>>{
 let mut args=std::env::args().skip(1);
 let path=args.next().ok_or("usage: belg2p-rs DICTIONARY.tsv [STRESSED TEXT]")?;
 let engine=Engine::new(Dictionary::from_reader(BufReader::new(File::open(path)?))?)?;
 let text=args.collect::<Vec<_>>().join(" ");
 if !text.is_empty(){println!("{}",engine.text(&text)?);}
 else{
    let mut out=io::stdout().lock();
    for line in io::stdin().lock().lines(){writeln!(out,"{}",engine.text(&line?)?)?;}
 }
 Ok(())
}
