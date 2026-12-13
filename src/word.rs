//! Port of WordInitialConverter's production path (debug logging excluded).
use crate::{dictionary::{Dictionary, Kind}, ipa, phoneme::*};
use std::sync::OnceLock;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WordContext {
    pub source: String,
    pub grammar_db_word: Option<String>,
    pub prefix: Option<String>,
    pub change: Option<String>,
    pub ka: bool,
}
#[derive(Clone, Debug)]
pub struct InitialWord { pub marked_word: String, pub context: WordContext, pub sounds: Vec<Sound> }
fn is_stress(c: char) -> bool { matches!(c,'+'|'\u{0301}'|'´') }
fn is_vowel(c: char) -> bool { "ёуеыаоэяіюЁУЕЫАОЭЯІЮ".contains(c) }
fn is_boundary(c: char) -> bool { matches!(c,'/'|'|'|'{'|'}') }
fn unstress(s: &str) -> String { s.chars().filter(|c| !is_stress(*c)).collect() }
fn stress_map(s: &str) -> Vec<bool> {
    let mut chars=s.chars().peekable();
    let mut out=Vec::new();
    while let Some(c)=chars.next() {
        if is_vowel(c) { out.push(chars.peek().copied().is_some_and(is_stress)); }
    }
    out
}
fn apply_stress(s:&str, map:&[bool]) -> Result<String,String> {
    let mut i=0;
    let mut out=String::new();
    for c in s.chars() {
        out.push(c);
        if is_vowel(c) {
            if *map.get(i).ok_or("prefix changes syllable count")? { out.push('\u{0301}'); }
            i+=1;
        }
    }
    Ok(out)
}
fn resource_lines(s: &'static str) -> impl Iterator<Item=&'static str> {
    s.lines().map(|l| l.split('#').next().unwrap().trim()).filter(|l| !l.is_empty())
}
fn prefixes() -> &'static [(&'static str,&'static str)] {
    static P: OnceLock<Vec<(&str,&str)>>=OnceLock::new();
    P.get_or_init(|| {
        let mut rows: Vec<_> = resource_lines(include_str!("../resources/prystauki.txt"))
            .map(|r| { let (a,b)=r.split_once('=').expect("prefix rule"); (a.trim(),b.trim()) })
            .filter(|(_,b)| *b!="?").collect();
        rows.sort_by_key(|(a,_)| std::cmp::Reverse(a.chars().count()));
        rows
    })
}
fn replace_initial_short_u(s: &str) -> (String, Option<char>) {
    if let Some(rest)=s.strip_prefix('ў') { (format!("у{rest}"),Some('ў')) }
    else if let Some(rest)=s.strip_prefix('Ў') { (format!("У{rest}"),Some('Ў')) }
    else {(s.to_owned(),None)}
}
fn mark_word(word:&str, db:&Dictionary, ctx:&mut WordContext) -> Result<String,String> {
    let (mut w, short_u)=replace_initial_short_u(word);
    let key=w.replace('ґ',"г").replace('Ґ',"Г");
    ctx.grammar_db_word=Some(key.clone());
    ctx.prefix=db.get(Kind::Prefix,&key).map(str::to_owned);
    ctx.change=db.get(Kind::Change,&key).map(str::to_owned);
    ctx.ka=db.has_ka(&key);
    if let Some(marked)=&ctx.prefix {
        let plain:String=marked.chars().filter(|c| !is_boundary(*c)).collect();
        if let Some(rest)=w.strip_prefix(&plain) { w=format!("{marked}{rest}"); }
        else if key.starts_with(&plain) {
            let mut letters=w.chars();
            let mut result=String::new();
            for c in marked.chars() {
                result.push(if is_boundary(c) { c } else {letters.next().ok_or("invalid prefix length")?});
            }
            result.extend(letters); w=result;
        }
    } else {
        let plain=unstress(&w);
        let lower=plain.to_lowercase();
        let lower_chars:Vec<_>=lower.chars().collect();
        for &(beg,result) in prefixes() {
            if !lower.starts_with(beg) || lower_chars.len()<=beg.chars().count() {continue;}
            let skip=result.chars().filter(|c| !is_boundary(*c)).count();
            if result.ends_with('/') && !beg.ends_with('й') {
                let next=lower_chars.get(skip).copied();
                if next.is_some_and(|c| "еёюя".contains(c)) {continue;}
            }
            if !result.is_empty() {
                let remainder:String=plain.chars().skip(skip).collect();
                w=apply_stress(&format!("{result}{remainder}"), &stress_map(&w))?;
            }
            break;
        }
    }
    if let Some((a,b))=ctx.change.as_deref().and_then(|s|s.split_once(':')) {
        if !a.is_empty() {w=w.replace(a,b);}
    }
    let lower=unstress(&w).to_lowercase();
    for prefix in resource_lines(include_str!("../resources/prystauki_zlucok.txt")) {
        if lower.starts_with(prefix) {w=w.replacen('-',"/",1);}
    }
    if let Some(c)=short_u {
        if w.starts_with('у') && c=='ў' || w.starts_with('У') && c=='Ў' {
            let rest:String=w.chars().skip(1).collect(); w=format!("{c}{rest}");
        }
    }
    Ok(w)
}
fn append_to_next(w:&str, has_next:bool) -> bool {
    has_next && matches!(unstress(w).to_lowercase().as_str(),"не"|"без"|"праз"|"з")
}
fn end_word(sounds:&mut [Sound], append:bool) {
    if let Some(last)=sounds.last_mut() {
        last.boundary_after|=WORD;
        if append {last.boundary_after|=PREPOSITION;}
    }
}
pub fn graphemes(marked:&str, word_index:usize) -> Result<Vec<Sound>,String> {
    use Base::*;
    let mut out:Vec<Sound>=Vec::new();
    for c in marked.to_lowercase().chars() {
        let boundary=match c {'ʼ'=>APOSTROPHE,'/'=>PREFIX,'|'=>ROOT,'-'=>HYPHEN,_=>0};
        if boundary!=0 { if let Some(p)=out.last_mut(){p.boundary_after|=boundary;} continue; }
        if matches!(c,'{'|'}'){continue;}
        if c=='ь' {if let Some(p)=out.last_mut(){p.softness=MARKED_SOFT;} continue;}
        if c=='\u{0301}' {
            let p=out.last_mut().ok_or("stress without preceding vowel")?;
            if !p.base.vowel() || p.boundary_after&(HYPHEN|WORD)!=0 {return Err("invalid stress position".into());}
            p.stress=true; continue;
        }
        if matches!(c,'ж'|'з') {
            if let Some(p)=out.last_mut() {
                if p.source=="д" && p.boundary_after==0 {
                    p.source.push(c); p.base=if c=='ж'{Dzh}else{Dz}; continue;
                }
            }
        }
        let base=match c {
            'а'|'я'=>A,'б'=>B,'в'=>V,'г'=>H,'ґ'=>G,'д'=>D,'е'|'э'=>E,'ё'|'о'=>O,
            'ж'=>Zh,'з'=>Z,'і'=>I,'й'=>J,'к'=>K,'л'=>L,'м'=>M,'н'=>N,'п'=>P,'р'=>R,
            'с'=>S,'т'=>T,'у'|'ю'=>U,'ў'=>ShortU,'ф'=>F,'х'=>Kh,'ц'=>Ts,'ч'=>Ch,'ш'=>Sh,'ы'=>Y,
            _=>return Err(format!("unknown grapheme {c:?} in {marked:?}")),
        };
        out.push(Sound{source:c.to_string(),base,softness:if "еёійюя".contains(c){MARKED_SOFT}else{0},
            stress:false,reduced:false,boundary_after:0,word_index});
    }
    Ok(out)
}
pub fn initialize(word:&str, word_index:usize, has_next:bool, db:&Dictionary) -> Result<InitialWord,String> {
    let plain:String=word.chars().filter(|c| !matches!(c,'('|')')).collect();
    let mut context=WordContext{source:word.to_owned(),..Default::default()};
    let fallback=plain.replace('ґ',"г").replace('Ґ',"Г");
    let fallback_lower=fallback.to_lowercase();
    let exception=db.get(Kind::Phonetic,&plain).or_else(|| {
        if plain!=fallback {db.get(Kind::Phonetic,&fallback).or_else(||db.get(Kind::Phonetic,&fallback_lower))}
        else {None}
    });
    let (marked_word,mut sounds)=if let Some(s)=exception {
        (plain.clone(),ipa::parse(s,word_index)?)
    } else {
        let marked=mark_word(&plain,db,&mut context)?;
        let sounds=graphemes(&marked,word_index)?;
        (marked,sounds)
    };
    end_word(&mut sounds,append_to_next(&marked_word,has_next));
    Ok(InitialWord{marked_word,context,sounds})
}
pub fn initialize_group(words:&[&str], db:&Dictionary) -> Result<(Vec<Sound>,Vec<WordContext>),String> {
    let mut sounds=Vec::new();
    let mut contexts=Vec::new();
    for (i,w) in words.iter().enumerate() {
        let initial=initialize(w,i,i+1<words.len(),db)?;
        sounds.extend(initial.sounds); contexts.push(initial.context);
    }
    // Upstream Fanetyka3.jakannie: unstressed е in не/без before stressed next vowel.
    for i in 0..sounds.len() {
        let h=&sounds[i];
        if h.source=="е" && !h.stress && matches!(contexts[h.word_index].source.to_lowercase().as_str(),"не"|"без") {
            if sounds[i+1..].iter().find(|h|h.base.vowel()).is_some_and(|h|h.stress) {sounds[i].base=Base::A;}
        }
    }
    Ok((sounds,contexts))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn marked_graphemes() {
        let s=graphemes("ад/зі́на-дзё",0).unwrap();
        assert_eq!(s[1].base,Base::D);
        assert_eq!(s[1].boundary_after,PREFIX);
        assert_eq!(s[2].base,Base::Z);
        assert!(s[3].stress);
        assert_eq!(s[5].boundary_after,HYPHEN);
        assert_eq!(s[6].base,Base::Dz);
        assert_eq!(s[7].softness,MARKED_SOFT);
        assert!(graphemes("б́",0).is_err());
    }
    #[test] fn dictionary_exception_and_context() {
        let d=Dictionary::from_reader("phonetic\tсло́ва\tˈs\u{032a}ɫɔʋa\nprefix\tадзі́на\tад/\nka\tадзі́на\t\n".as_bytes()).unwrap();
        let a=initialize("сло́ва",0,false,&d).unwrap();
        assert!(a.sounds[2].stress);
        assert_eq!(a.sounds.last().unwrap().boundary_after,WORD);
        let b=initialize("адзі́на",0,false,&d).unwrap();
        assert!(b.context.ka);
        assert_eq!(b.marked_word,"ад/зі́на");
    }
    #[test] fn jakannie() {
        let (s,_)=initialize_group(&["не","ха́та"],&Dictionary::default()).unwrap();
        assert_eq!(s[1].base,Base::A);
        assert_eq!(s[1].boundary_after,WORD|PREPOSITION);
    }
}
