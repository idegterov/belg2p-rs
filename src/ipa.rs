//! Port of upstream IPAReader; final syllabic stress formatter is not yet implemented.
use crate::phoneme::{Base, Sound, ASSIMILATED_SOFT, MARKED_SOFT, WORD};
use std::sync::OnceLock;

const BASES: [Base; 32] = {
    use Base::*;
    [A,B,V,Beta,H,G,D,E,Dzh,Dz,Zh,Z,I,K,L,M,LabiodentalM,N,O,P,R,S,T,U,ShortU,F,Kh,Ts,Ch,Sh,Y,J]
};
fn decode_properties(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            assert_eq!(chars.next(), Some('u'), "unexpected properties escape");
            let hex: String = chars.by_ref().take(4).collect();
            out.push(char::from_u32(u32::from_str_radix(&hex,16).unwrap()).unwrap());
        } else { out.push(c); }
    }
    out
}
#[derive(Clone, Debug)]
struct Entry { ipa: String, base: Base, softness: u8, reduced: bool }
fn entries() -> &'static [Entry] {
    static TABLE: OnceLock<Vec<Entry>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut rows = Vec::new();
        for row in include_str!("../resources/str/out_ipa.txt").lines() {
            if row.trim().is_empty() || row.starts_with('#') { continue; }
            let (k,v) = row.split_once('=').expect("IPA property");
            let (base, softness, reduced) = match k {
                "ɐ" => (Base::A,0,true), "ə" => (Base::Y,0,true), "j" => (Base::J,MARKED_SOFT,false),
                _ => { let (symbol, softness) = k.strip_suffix('ь').map_or((k,0), |s| (s,ASSIMILATED_SOFT));
                    (*BASES.iter().find(|b| b.symbol()==symbol).expect("known base"), softness,false) }
            };
            rows.push(Entry { ipa:decode_properties(v), base, softness, reduced });
        }
        rows.sort_by_key(|r| std::cmp::Reverse(r.ipa.chars().count()));
        rows
    })
}
pub fn parse(input: &str, word_index: usize) -> Result<Vec<Sound>, String> {
    let mut remaining = input;
    let mut out: Vec<Sound> = Vec::new();
    let mut stress = false;
    let mut previous: Option<usize> = None;
    while !remaining.is_empty() {
        if let Some(s) = remaining.strip_prefix(' ') {
            if let Some(i) = previous { out[i].boundary_after |= WORD; }
            remaining=s; continue;
        }
        if let Some(s) = remaining.strip_prefix('ˈ') { stress=true; remaining=s; continue; }
        if let Some(s) = remaining.strip_prefix('ː') {
            let i=previous.ok_or("length mark without sound")?;
            let copy=out[i].clone(); out.push(copy); remaining=s; continue;
        }
        let entry=entries().iter().find(|r| remaining.starts_with(&r.ipa))
            .ok_or_else(|| format!("unknown IPA sequence {remaining:?} in {input:?}"))?;
        let stressed=stress && entry.base.vowel();
        if stressed { stress=false; }
        out.push(Sound { source:entry.ipa.clone(),base:entry.base,softness:entry.softness,stress:stressed,
            reduced:entry.reduced,boundary_after:0,word_index });
        previous=Some(out.len()-1);
        remaining=&remaining[entry.ipa.len()..];
    }
    if stress { return Err(format!("unresolved IPA stress: {input}")); }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn inventory_is_complete() {
        assert_eq!(entries().len(),52);
        for entry in entries() {
            let parsed=parse(&entry.ipa,0).unwrap();
            assert_eq!(parsed.len(),1);
            assert_eq!(parsed[0].base,entry.base);
            assert_eq!(parsed[0].softness,entry.softness);
        }
    }
    #[test] fn stress_and_length() {
        let s=parse("ˈmʲas\u{032a}ːa",2).unwrap();
        assert_eq!(s.len(),5);
        assert!(s[1].stress);
        assert_eq!(s[2],s[3]);
        assert_eq!(s[0].softness,ASSIMILATED_SOFT);
        assert!(parse("ˈm",0).is_err());
        assert!(parse("ː",0).is_err());
    }
}

#[derive(Clone)]
struct Part { text:String, category:char, consonant:bool, stress:bool, space:bool, boundary:u8, stress_before:bool }
fn output_map(data:&str)->std::collections::BTreeMap<&str,String>{
    data.lines().filter_map(|s|s.split_once('=')).map(|(k,v)|(k,decode_properties(v))).collect()
}
fn ipa_map()->&'static std::collections::BTreeMap<&'static str,String>{
    static M:OnceLock<std::collections::BTreeMap<&str,String>>=OnceLock::new();
    M.get_or_init(||output_map(include_str!("../resources/str/out_ipa.txt")))
}
fn stress_patterns()->&'static std::collections::BTreeMap<String,usize>{
    static M:OnceLock<std::collections::BTreeMap<String,usize>>=OnceLock::new();
    M.get_or_init(||include_str!("../resources/str/ipa_stress.txt").lines().map(|s|s.split('#').next().unwrap().trim()).filter(|s|!s.is_empty()).map(|s|{
        let p=s.chars().position(|c|c=='ˈ').expect("stress pattern");(s.replace('ˈ',""),p)
    }).collect())
}
pub fn format(sounds:&[Sound])->Result<String,String>{
    use crate::phoneme::{PREFIX,ROOT,HYPHEN,PREPOSITION};
    let mut parts:Vec<Part>=Vec::new();
    for h in sounds {
        let symbol=h.full_symbol().map_err(str::to_owned)?;
        let text=ipa_map().get(symbol.as_str()).ok_or_else(||format!("no IPA for {symbol}"))?.clone();
        let category=if matches!(h.base,Base::ShortU|Base::J|Base::R){'J'}else if h.base.vowel(){'H'}else if h.base.sonorant(){'S'}else{'Z'};
        parts.push(Part{text,category,consonant:!h.base.vowel(),stress:h.stress,space:h.boundary_after&(WORD|PREPOSITION)!=0,boundary:h.boundary_after,stress_before:false});
    }
    let mut i=1;
    while i<parts.len(){
        if parts[i-1].consonant&&parts[i].consonant&&parts[i-1].text==parts[i].text{
            let cur=parts.remove(i);
            let prior=parts[i-1].boundary;
            if i>1{parts[i-2].boundary|=prior;parts[i-1].boundary=0;}
            let prev=&mut parts[i-1];
            prev.text.push('ː');prev.stress|=cur.stress;prev.space=cur.space;prev.boundary|=cur.boundary;
        }else{i+=1;}
    }
    for i in 0..parts.len(){
        if !parts[i].stress{continue}
        let mut start=0;let mut after_prefix=None;
        for j in (0..i).rev(){
            let h=&parts[j];
            if h.space||h.boundary&(ROOT|HYPHEN)!=0{start=j+1;break}
            if h.category=='H'{start=after_prefix.unwrap_or(j);break}
            if h.boundary&PREFIX!=0{after_prefix=Some(j+1);}
        }
        let pattern:String=parts[start..=i].iter().map(|h|h.category).collect();
        let pos=if let Some(offset)=stress_patterns().get(&pattern){start+offset}else{
            let mut found=0;
            for j in (0..i).rev(){
                if parts[j].space{found=j+1;break}
                if parts[j].category=='H'{found=i-1;break}
            }
            found
        };
        parts.get_mut(pos).ok_or("invalid stress offset")?.stress_before=true;
    }
    if let Some(last)=parts.last_mut(){last.space=false;}
    let mut out=String::new();
    for h in parts{if h.stress_before{out.push('ˈ');}out.push_str(&h.text);if h.space{out.push(' ');}}
    Ok(out)
}
pub fn format_school(sounds:&[Sound])->Result<String,String>{
    use crate::phoneme::PREPOSITION;
    static M:OnceLock<std::collections::BTreeMap<&str,String>>=OnceLock::new();
    let map=M.get_or_init(||output_map(include_str!("../resources/str/out_skolny.txt")));
    let mut out=String::new();let mut prev=String::new();
    for h in sounds{
        let symbol=h.full_symbol().map_err(str::to_owned)?;
        let value=map.get(symbol.as_str()).ok_or_else(||format!("no school notation for {symbol}"))?;
        if !h.base.vowel()&&value==&prev{
            if out.ends_with(' '){out.pop();}
            out.push(':');
        }else{out.push_str(value);}
        prev=value.clone();
        if h.stress{out.push('\u{0301}');}
        if h.boundary_after&(WORD|PREPOSITION)!=0{out.push(' ');}
    }
    Ok(out.trim().to_owned())
}

/// Convert one native BelG2P phone to the VoXtream3-compatible inventory.
/// This deliberately approximates a few articulatory distinctions to match
/// the pretrained Belarusian eSpeak representation; native IPA is unchanged.
fn voxtream_phone(native: &str) -> String {
    match native {
        "ʋ" | "β\u{031e}" => "v".to_owned(),
        "ʋʲ" | "β\u{031e}ʲ" => "vʲ".to_owned(),
        "ɫ" => "l".to_owned(),
        "ɱ" => "m".to_owned(),
        "g" => "ɡ".to_owned(),
        "gʲ" => "ɡʲ".to_owned(),
        "t͡ʂ" => "ʈʂ".to_owned(),
        // Neither the native dʐ nor eSpeak ɖʐ is a known root in v3.
        // Use the nearest available voiced affricate, not UNK.
        "d͡ʐ" => "dʒ".to_owned(),
        _ => native.chars().filter(|c| !matches!(c,'\u{032a}'|'\u{0331}'|'\u{035f}'|'\u{0361}')).collect(),
    }
}

/// A pipe-delimited phone stream (spaces between phonetic word groups).
/// Stress is attached to the actual stressed vowel, not the syllable onset.
/// The input sounds already include the native engine's contextual rules.
pub fn format_voxtream3(sounds: &[Sound]) -> Result<String, String> {
    use crate::phoneme::PREPOSITION;
    // Keep distinct native sounds distinct even if their projected IPA matches.
    let mut parts: Vec<(String, String, bool, bool, bool, bool)> = Vec::new();
    for h in sounds {
        let symbol = h.full_symbol().map_err(str::to_owned)?;
        let native = ipa_map().get(symbol.as_str()).ok_or_else(|| format!("no IPA for {symbol}"))?;
        let space = h.boundary_after & (WORD | PREPOSITION) != 0;
        let consonant = !h.base.vowel();
        if let Some(last) = parts.last_mut() {
            if consonant && last.2 && !last.4 && last.0 == *native {
                last.5 = true; // geminate length
                last.3 |= h.stress;
                last.4 = space;
                continue;
            }
        }
        parts.push((native.clone(), voxtream_phone(native), consonant, h.stress, space, false));
    }
    let mut out = String::new();
    for (i, (_, phone, _, stress, space, long)) in parts.iter().enumerate() {
        if i > 0 { out.push(if parts[i-1].4 { ' ' } else { '|' }); }
        if *stress { out.push('ˈ'); }
        out.push_str(phone);
        if *long { out.push('ː'); }
        let _ = space;
    }
    Ok(out)
}

#[cfg(test)]
mod voxtream_tests {
    use super::*;
    #[test]
    fn known_incompatible_phones_are_mapped() {
        for (src, dst) in [
            ("s\u{0331}ʲ","sʲ"), ("z\u{0331}ʲ","zʲ"),
            ("t͡\u{035f}sʲ","tsʲ"), ("d͡\u{035f}zʲ","dzʲ"),
            ("t͡s\u{032a}","ts"), ("d͡z\u{032a}","dz"),
            ("t͡ʂ","ʈʂ"), ("d͡ʐ","dʒ"),
            ("β\u{031e}","v"), ("β\u{031e}ʲ","vʲ"),
            ("t\u{032a}ʲ","tʲ"), ("d\u{032a}ʲ","dʲ"),
            ("ɫ","l"), ("ɱ","m"), ("ʋ","v"), ("ɐ","ɐ"), ("ə","ə")
        ] { assert_eq!(voxtream_phone(src),dst); }
    }
    #[test]
    fn vowel_stress_length_and_word_boundaries() {
        let mut sounds = parse("ˈmʲas\u{032a}ːa",0).unwrap();
        assert_eq!(format_voxtream3(&sounds).unwrap(),"mʲ|ˈa|sː|a");
        sounds[3].boundary_after |= WORD;
        assert_eq!(format_voxtream3(&sounds).unwrap(),"mʲ|ˈa|sː a");
        let s = parse("s\u{032a} s\u{032a}",0).unwrap();
        assert_eq!(format_voxtream3(&s).unwrap(),"s s");
    }
}
