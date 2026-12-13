//! Port of upstream TSV conditions and eight ordered phonetic processes.
//! The caller owns convergence; IPA formatting is a separate module.
use crate::{phoneme::*,word::WordContext};
use std::collections::{BTreeMap,BTreeSet};

#[derive(Default,Debug)]
struct Mask{yes:u8,no:u8,error:u8}
impl Mask{
 fn read(&mut self,s:&str,b:u8)->Result<(),String>{match s.trim(){""=>{},"так"=>self.yes|=b,"не"=>self.no|=b,"-"=>self.error|=b,_=>return Err(format!("invalid mask {s}"))} Ok(())}
 fn matches(&self,v:u8)->Result<bool,String>{if self.error&v!=0{return Err("forbidden rule feature".into())} Ok(if self.yes!=0{self.yes&v!=0}else{self.no&v==0})}
}
#[derive(Default,Debug)]
struct Check{which:Vec<String>,boundary:Mask,soft:Mask,stress:Mask}
fn category(s:&str,b:Base)->bool{use Base::*;match s{
 "любы"=>true,"звонкі"=>b.voiced_pair(),"глухі"=>b.voiceless(),"галосны"=>b.vowel(),"зычны"=>!b.vowel(),
 "шыпячы"=>matches!(b,Sh|Zh|Dzh|Ch),"свісцячы"=>matches!(b,S|Z|Dz|Ts),"санорны"=>b.sonorant(),_=>s==b.symbol()}}
impl Check{
 fn flags(&self,b:u8,s:u8,t:bool)->Result<bool,String>{Ok(self.boundary.matches(b)?&&self.soft.matches(s)?&&self.stress.matches(t as u8)?)}
}
#[derive(Debug)]
struct Rule{name:String,action:String,before:Option<Check>,checks:Vec<Check>,required:usize}
impl Rule{
 fn matches(&self,s:&[Sound],p:usize)->Result<bool,String>{
  if p>s.len()||s.len()-p<self.required{return Ok(false)}
  if let Some(c)=&self.before{let (b,m,t)=if p==0{(WORD,0,false)}else{let h=&s[p-1];(h.boundary_after,h.softness,h.stress)};if !c.flags(b,m,t)?{return Ok(false)}}
  let pairs=self.checks.iter().zip(&s[p..]);
  for (c,h) in pairs.clone(){if !c.which.iter().any(|w|category(w,h.base)){return Ok(false)}}
  for (c,h) in pairs{if !c.flags(h.boundary_after,h.softness,h.stress)?{return Ok(false)}}
  Ok(true)
 }
}
fn parse_rules(data:&str,actions:&BTreeMap<&str,&str>)->Result<Vec<Rule>,String>{
 let rows:Vec<Vec<&str>>=data.lines().map(|l|l.split('\t').collect()).collect();
 let mut out=Vec::new();let mut seen=BTreeSet::new();
 for (i,row) in rows.iter().enumerate(){
  if row.first()!=Some(&"З'ява:"){continue}
  let name=row.get(1).and_then(|x|x.split_once('/')).ok_or("missing rule name")?.0.trim();
  if !seen.insert(name){return Err(format!("duplicate rule {name}"))}
  let action=actions.get(name).ok_or_else(||format!("missing action for {name}"))?.to_string();
  let start=(i+1..rows.len()).find(|&j|rows[j].first()==Some(&"Умовы:")).ok_or("missing condition table")?;
  let headers=["Умовы:","якія гукі","апостраф","прыстаўка+(прыстаўка ці корань)","корань+корань","мяжа слова","злучок","мяккасць - асіміляцыйная","мяккасць - пазначаная","націск"];
  for (offset,header) in headers.iter().enumerate(){if rows.get(start+offset).and_then(|r|r.first())!=Some(header){return Err(format!("wrong header {name}: {header}"))}}
  let mut rule=Rule{name:name.to_owned(),action,before:None,checks:Vec::new(),required:0};
  let cell=|r:usize,c:usize|rows[start+r].get(c).copied().unwrap_or("");
  let mut previous_boundary=false;
  for (col,header) in rows[start].iter().enumerate().skip(1){
   if header.trim().is_empty(){break}
   if *header=="мяжа"{
    if previous_boundary{return Err(format!("adjacent boundaries {name}"))}
    let check=if let Some(c)=rule.checks.last_mut(){c}else{rule.before.get_or_insert_with(Check::default)};
    for (r,flag) in [(2,APOSTROPHE),(3,PREFIX|PREPOSITION),(4,ROOT),(5,WORD),(6,HYPHEN)]{check.boundary.read(cell(r,col),flag)?}
    if check.boundary.yes!=0&&check.boundary.no!=0{return Err(format!("mixed boundary conditions {name}"))}
    previous_boundary=true;
   }else{
    let n=rule.checks.len()+1;let optional=format!("гук {n} (неабавязковы)");
    if *header!=format!("гук {n}")&&*header!=optional{return Err(format!("unknown column {header}"))}
    if n>1&&!previous_boundary{return Err(format!("adjacent sound columns {name}"))}
    let mut c=Check{which:cell(1,col).split_whitespace().map(str::to_owned).collect(),..Default::default()};
    if c.which.is_empty(){return Err(format!("empty sound condition {name}"))}
    c.soft.read(cell(7,col),ASSIMILATED_SOFT)?;c.soft.read(cell(8,col),MARKED_SOFT)?;c.stress.read(cell(9,col),1)?;
    if c.soft.yes!=0&&c.soft.no!=0{return Err(format!("mixed softness {name}"))}
    if *header!=optional{if rule.required!=rule.checks.len(){return Err(format!("required after optional {name}"))} rule.required+=1;}
    rule.checks.push(c);previous_boundary=false;
   }
  }
  out.push(rule);
 }
 Ok(out)
}
pub struct Rules{families:Vec<Vec<Rule>>,soft:BTreeMap<(String,String),(bool,bool)>}
impl Rules{
 pub fn load()->Result<Self,String>{
  let actions:BTreeMap<_,_>=include_str!("../resources/tables/actions.tsv").lines().map(|s|s.split_once('\t').unwrap()).collect();
  let tables=[include_str!("../resources/tables/UstaunyJ.tsv"),"",include_str!("../resources/tables/Sprascennie.tsv"),include_str!("../resources/tables/Prypadabniennie.tsv"),include_str!("../resources/tables/AhlusennieAzvancennie.tsv"),include_str!("../resources/tables/SypiacyjaSvisciacyja.tsv"),include_str!("../resources/tables/Redukavanyja.tsv"),include_str!("../resources/tables/Pazicyjnyja.tsv")];
  let families:Vec<_>=tables.iter().map(|s|parse_rules(s,&actions)).collect::<Result<_,_>>()?;
  if families.iter().map(Vec::len).sum::<usize>()!=actions.len(){return Err("rule/action coverage mismatch".into())}
  let data=include_str!("../resources/tables/Miakkasc.tsv");
  let mut rows=data.lines().map(|s|s.split('\t').collect::<Vec<_>>()).skip_while(|r|r.first()!=Some(&"Cross"));
  let header=rows.next().ok_or("missing softness matrix")?;
  let cols:Vec<_>=header.iter().skip(1).map(|s|s.trim()).take_while(|s|!s.is_empty()).collect();
  let mut soft=BTreeMap::new();
  for row in rows.take_while(|r|!r[0].trim().is_empty()){
   let a=row[0].trim();
   for (i,b) in cols.iter().enumerate(){
    let cell=row.get(i+1).ok_or("short matrix row")?.trim().trim_end_matches('?');
    if let Some(suffix)=cell.strip_prefix(&format!("{a}{b}")){
     if !matches!(suffix,""|"*"|"+"|"+*"|"*+"){return Err(format!("invalid matrix cell {cell}"))}
     soft.insert((a.to_owned(),b.to_string()),(suffix.contains('*'),suffix.contains('+')));
    }
   }
  }
  if soft.is_empty(){return Err("empty softness matrix".into())}
  Ok(Self{families,soft})
 }
 pub fn count(&self)->usize{self.families.iter().map(Vec::len).sum()}
 pub fn pass(&self,s:&mut Vec<Sound>,ctx:&[WordContext])->Result<(),String>{
  for (i,family) in self.families.iter().enumerate(){
   if i==1{
    for p in (0..s.len().saturating_sub(1)).rev(){
     let (a,b)=(&s[p],&s[p+1]);if a.softness!=0||b.softness==0{continue}
     if let Some(&(inner,outer))=self.soft.get(&(a.base.symbol().to_owned(),b.base.symbol().to_owned())){
      let m=a.boundary_after;let word=m&(HYPHEN|WORD)!=0&&m&PREPOSITION==0;
      let internal=m&(ROOT|PREFIX|PREPOSITION|APOSTROPHE)!=0;
      if if word{outer}else if internal{inner}else{true}{s[p].softness=ASSIMILATED_SOFT;}
     }
    }
   }
   for rule in family{
    for p in (0..=s.len()).rev(){
     if rule.matches(s,p).map_err(|e|format!("{}: {e}",rule.name))?{
      apply(&rule.action,s,p,ctx).map_err(|e|format!("{}: {e}",rule.name))?;
     }
    }
   }
  }
  Ok(())
 }
}
fn remove_after(s:&mut Vec<Sound>,p:usize){let h=s.remove(p+1);s[p].source.push_str(&h.source);s[p].boundary_after|=h.boundary_after;}
fn remove_before(s:&mut Vec<Sound>,p:usize){let h=s.remove(p-1);if p>=2{s[p-2].boundary_after|=h.boundary_after;}s[p-1].source=format!("{}{}",h.source,s[p-1].source);}
fn inserted(b:Base)->Sound{Sound{source:String::new(),base:b,softness:if b==Base::J{MARKED_SOFT}else{0},stress:false,reduced:false,boundary_after:0,word_index:usize::MAX}}
fn map(b:Base,pairs:&[(Base,Base)])->Result<Base,String>{pairs.iter().find(|p|p.0==b).map(|p|p.1).ok_or_else(||format!("no mapping for {b:?}"))}
fn apply(action:&str,s:&mut Vec<Sound>,p:usize,ctx:&[WordContext])->Result<(),String>{
 use Base::*;
 let previous=if p>0{Some(s[p-1].base)}else{None};
 let voiced=[(B,P),(D,T),(Dz,Ts),(Z,S),(Zh,Sh),(Dzh,Ch),(H,Kh),(G,K)];
 let hiss=[(Sh,S),(Zh,Z),(Dzh,Dz),(Ch,Ts)];
 let whistle=[(T,Ch),(S,Sh),(Z,Zh),(Dz,Dzh),(Ts,Ch)];
 match action{
 "UstaunyJ.zi2"=>{if s.get(p+2).is_none_or(|h|h.base!=ShortU){s[p+1].base=J;}},
 "UstaunyJ.pin"=>{if ctx.get(s[p].word_index).and_then(|c|c.change.as_deref())!=Some("^і"){s.insert(p,inserted(J));}},
 "UstaunyJ.pinn"=>s[p+1].base=J,
 "UstaunyJ.mcz"=>{s[p+1].base=Y;s[p+1].softness=0;},
 "UstaunyJ.pss"|"UstaunyJ.jhal"|"UstaunyJ.pryhauj"|"UstaunyJ.jpry"=>s.insert(p+1,inserted(J)),
 "UstaunyJ.jpac"|"UstaunyJ.japo"=>s.insert(p,inserted(J)),
 "UstaunyJ.jmiaczy"|"UstaunyJ.jmiac"=>{if s[p].base!=J{s.insert(p+1,inserted(J));}},
 "Sprascennie.sck"=>{if previous.is_none_or(|b|b.vowel()){remove_after(s,p);}},
 "Sprascennie.stc"|"Sprascennie.stn"|"Sprascennie.sts"|"Sprascennie.zdc"|"Sprascennie.cch"|"Sprascennie.zdt"|"Sprascennie.zss"=>remove_after(s,p),
 "Sprascennie.sss"|"Sprascennie.pryTSe"=>remove_before(s,p+1),
 "Sprascennie.sks"|"Sprascennie.ntsc"|"Sprascennie.nts"|"Sprascennie.sssy"=>remove_before(s,p+2),
 "Sprascennie.ts"|"Sprascennie.ts_miaza"=>{if previous!=Some(N){s[p].base=Ts;if action=="Sprascennie.ts"{remove_after(s,p);}}},
 "Sprascennie.cc"=>{s[p+1].base=Ch;s[p+1].softness=0;},
 "Sprascennie.h3"=>{if s[p].base==s[p+1].base&&s[p+1].base==s[p+2].base{remove_before(s,p+2);}},
 "Prypadabniennie.ct"=>{s[p].base=s[p+1].base;s[p].softness=0;},
 "Prypadabniennie.eq2"=>s[p].softness=0,
 "Prypadabniennie.pryTS"=>s[p+1].base=Ch,
 "Prypadabniennie.prySPZSPZS"=>s[p+1].base=s[p+2].base,
 "Prypadabniennie.gh"=>s[p].base=H,
 "Prypadabniennie.dzd"=>{s[p].base=D;s[p].softness=0;},
 "AhlusennieAzvancennie.ahlusennie"=>s[p].base=map(s[p].base,&voiced)?,
 "AhlusennieAzvancennie.azvancennie"=>s[p].base=map(s[p].base,&voiced.map(|(a,b)|(b,a)))?,
 "SypiacyjaSvisciacyja.sycdz"=>{if ctx.get(s[p].word_index).is_some_and(|c|c.ka){s[p].base=map(s[p].base,&hiss)?;}},
 "SypiacyjaSvisciacyja.sv"=>{s[p].base=map(s[p].base,&whistle)?;s[p].softness=0;},
 "SypiacyjaSvisciacyja.ss"=>s[p].base=map(s[p].base,&hiss)?,
 "Redukavanyja.r"|"Redukavanyja.l"=>{
  let(mut before,mut after,mut sb,mut sa)=(0,0,0,0);
  for h in s[..p].iter().rev(){if h.boundary_after&(WORD|HYPHEN)!=0{break} before+=h.base.vowel() as usize;sb+=h.stress as usize;}
  for h in &s[p..]{after+=h.base.vowel() as usize;sa+=h.stress as usize;if h.boundary_after&(WORD|HYPHEN)!=0{break}}
  if before+after>0{let root=after>0&&(sa>0||!(after==1&&(before>1||sb>0)));let mut h=inserted(if root{Y}else{A});h.reduced=true;s.insert(p+1,h);}
 },
 "Pazicyjnyja.b"=>s[p].base=Beta,
 "Pazicyjnyja.fh"=>s[p+1].base=ShortU,
 "Pazicyjnyja.fz"=>s[p+1].base=V,
 "Pazicyjnyja.m"=>s[p].base=LabiodentalM,
 _=>return Err(format!("unimplemented action {action}"))
 }
 Ok(())
}

#[cfg(test)] mod tests{
 use super::*;
 #[test] fn loads_all_cases(){let rules=Rules::load().unwrap();assert_eq!(rules.count(),47);}
 #[test] fn final_devoicing(){let rules=Rules::load().unwrap();let(mut s,c)=crate::word::initialize_group(&["ду́б"],&crate::dictionary::Dictionary::default()).unwrap();rules.pass(&mut s,&c).unwrap();assert_eq!(s.last().unwrap().base,Base::P);}
}
