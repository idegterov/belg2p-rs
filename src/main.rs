use belg2p::{dictionary::Dictionary,engine::Engine};
use std::{fs::File,io::{self,BufRead,BufWriter,Write}};
fn main()->Result<(),Box<dyn std::error::Error>>{
 let mut args=std::env::args().skip(1);
 let path=args.next().ok_or("usage: belg2p-rs DICTIONARY.{fst,tsv} [STRESSED TEXT] | --pack INPUT.tsv OUTPUT.fst")?;
 if path=="--pack"{
    let source=args.next().ok_or("missing TSV source")?;
    let target=args.next().ok_or("missing packed output")?;
    if args.next().is_some(){return Err("unexpected pack argument".into())}
    let d=Dictionary::from_path(source)?;
    let mut out=BufWriter::new(File::create(target)?);
    d.write_compact(&mut out)?;out.flush()?;return Ok(())
 }
 let engine=Engine::new(Dictionary::from_path(path)?)?;
 let text=args.collect::<Vec<_>>().join(" ");
 if !text.is_empty(){println!("{}",engine.text(&text)?);}
 else{
    let mut out=io::stdout().lock();
    for line in io::stdin().lock().lines(){writeln!(out,"{}",engine.text(&line?)?)?;}
 }
 Ok(())
}
