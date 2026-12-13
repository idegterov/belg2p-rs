//! Native word-to-IPA conversion. Requires normalized, stressed input.
use crate::{dictionary::Dictionary,ipa,rules::Rules,word};
pub struct Engine { dictionary:Dictionary, rules:Rules }
impl Engine {
 pub fn new(dictionary:Dictionary)->Result<Self,String>{Ok(Self{dictionary,rules:Rules::load()?})}
 pub fn words(&self,words:&[&str])->Result<String,String>{
    self.words_mode(words, false)
 }
 /// Emit pipe-separated VoXtream3-compatible phonemes.
 pub fn words_voxtream3(&self,words:&[&str])->Result<String,String>{
    self.words_mode(words, true)
 }
 fn words_mode(&self,words:&[&str],voxtream:bool)->Result<String,String>{
    let(mut sounds,ctx)=word::initialize_group(words,&self.dictionary)?;
    let mut prev=(ipa::format(&sounds)?,ipa::format_school(&sounds)?);
    for _ in 1..100{
        self.rules.pass(&mut sounds,&ctx)?;
        let next=(ipa::format(&sounds)?,ipa::format_school(&sounds)?);
        if next==prev{return if voxtream {ipa::format_voxtream3(&sounds)} else {Ok(next.0)}}
        prev=next;
    }
    Err("phonetic rule convergence limit exceeded".into())
 }
 pub fn text(&self,text:&str)->Result<String,String>{
    self.text_mode(text,false)
 }
 /// Emit VoXtream3-compatible phone groups with the native phonological rules.
 pub fn text_voxtream3(&self,text:&str)->Result<String,String>{
    self.text_mode(text,true)
 }
 fn text_mode(&self,text:&str,voxtream:bool)->Result<String,String>{
    fn letter(c:char)->bool{"ёйцукенгшўзх'фывапролджэячсмітьбюґ|ʼ\u{0301}".contains(c.to_lowercase().next().unwrap_or(c))}
    let mut normalized=String::with_capacity(text.len());
    for c in text.chars(){if c!=' '||!normalized.ends_with(' '){normalized.push(c);}}
    let mut out=String::new();let mut words:Vec<String>=Vec::new();let mut word=String::new();
    let chars:Vec<char>=normalized.chars().collect();
    for (i,&c) in chars.iter().enumerate(){
        if letter(c)||(c=='-'&&i>0&&i+1<chars.len()&&letter(chars[i-1])&&letter(chars[i+1])){
            word.push(c);continue
        }
        if !word.is_empty(){words.push(std::mem::take(&mut word));}
        if c==' ' {if words.is_empty(){out.push(c);}}
        else {
            if !words.is_empty(){out.push_str(&self.words_mode(&words.iter().map(String::as_str).collect::<Vec<_>>(),voxtream)?);words.clear();}
            if i>0&&chars[i-1]==' '&&!out.ends_with(' '){out.push(' ');}
            out.push(c);
        }
    }
    if !word.is_empty(){words.push(word);}
    if !words.is_empty(){out.push_str(&self.words_mode(&words.iter().map(String::as_str).collect::<Vec<_>>(),voxtream)?);}
    if text.ends_with(' ')&&!out.ends_with(' '){out.push(' ');}
    Ok(out)
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn voxtream3_mode(){
  let e=Engine::new(Dictionary::default()).unwrap();
  assert_eq!(e.text_voxtream3("кі.").unwrap(),"kʲ|i.");
  assert_eq!(e.text_voxtream3("лё,  кі").unwrap(),"lʲ|ɔ, kʲ|i");
  assert_eq!(e.text("кі.").unwrap(),"kʲi.");
 }
 #[test] fn text_boundaries(){
  let e=Engine::new(Dictionary::default()).unwrap();
  for (input,expected) in [
   ("кі.","kʲi."),("лё  кі","lʲɔ kʲi"),("лё,  кі","lʲɔ, kʲi"),
   ("лё  .","lʲɔ ."),("  лё  "," lʲɔ "),("- лё -","- lʲɔ -"),
   ("па-беларуску","pabʲɛɫarus̪ku"),("",""),("   "," "),("  ,  "," , ")
  ]{assert_eq!(e.text(input).unwrap(),expected,"{input:?}");}
 }
}
