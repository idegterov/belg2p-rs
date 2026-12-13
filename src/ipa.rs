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
