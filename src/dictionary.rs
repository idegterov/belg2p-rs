//! Portable dictionary exported from the four upstream CFSA2 automata.
use std::{collections::BTreeMap, io::{self, BufRead, Read, Write, BufReader}, fs::File, path::Path};
use fst::{Map, MapBuilder};
const MAGIC: &[u8;8] = b"BG2PFST1";
fn invalid(message: impl Into<String>) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, message.into()) }
fn fst_error(e: fst::Error) -> io::Error { invalid(e.to_string()) }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Prefix, Change, Phonetic, Ka }
impl Kind {
    fn parse(s: &str) -> Option<Self> {
        match s { "prefix" => Some(Self::Prefix), "change" => Some(Self::Change),
            "phonetic" => Some(Self::Phonetic), "ka" => Some(Self::Ka), _ => None }
    }
    fn index(self) -> usize { self as usize }
}

#[derive(Debug)]
enum Storage { Tree([BTreeMap<String,String>;4]), Compact{ maps:[Map<Vec<u8>>;4], pool:String } }
#[derive(Debug)]
pub struct Dictionary { storage:Storage }
impl Default for Dictionary {
 fn default()->Self { Self{storage:Storage::Tree(Default::default())} }
}
impl Dictionary {
    pub fn from_reader(reader: impl BufRead) -> io::Result<Self> {
        let mut result = Self::default();
        let Storage::Tree(maps)=&mut result.storage else { unreachable!() };
        for (i, line) in reader.lines().enumerate() {
            let line = line?;
            let fields: Vec<_> = line.split('\t').collect();
            let invalid = || io::Error::new(io::ErrorKind::InvalidData, format!("invalid dictionary row {}", i + 1));
            if fields.len() != 3 || fields[1].is_empty() { return Err(invalid()); }
            let kind = Kind::parse(fields[0]).ok_or_else(invalid)?;
            if maps[kind.index()].insert(fields[1].to_owned(), fields[2].to_owned()).is_some() {
                return Err(io::Error::new(io::ErrorKind::InvalidData, format!("duplicate dictionary key at row {}", i+1)));
            }
        }
        Ok(result)
    }
    pub fn get(&self, kind: Kind, word: &str) -> Option<&str> {
        match &self.storage {
            Storage::Tree(maps)=>maps[kind.index()].get(word).map(String::as_str),
            Storage::Compact{maps,pool}=>{
                let packed=maps[kind.index()].get(word)?;
                let start=(packed>>32) as usize;
                let end=start.checked_add((packed&0xffff_ffff) as usize)?;
                pool.get(start..end)
            }
        }
    }
    pub fn has_ka(&self, word: &str) -> bool { self.get(Kind::Ka, word).is_some() }
    pub fn len(&self, kind: Kind) -> usize {
        match &self.storage {Storage::Tree(m)=>m[kind.index()].len(),Storage::Compact{maps,..}=>maps[kind.index()].len()}
    }
    /// Read either a portable TSV or a versioned packed dictionary.
    pub fn from_path(path:impl AsRef<Path>)->io::Result<Self>{
        let mut reader=BufReader::new(File::open(path)?);
        if reader.fill_buf()?.starts_with(MAGIC){Self::from_compact(reader)}else{Self::from_reader(reader)}
    }
    /// Offline build, deterministic byte order and shared UTF-8 value pool.
    pub fn write_compact(&self, mut out:impl Write)->io::Result<()>{
        let Storage::Tree(maps)=&self.storage else{return Err(invalid("packing requires TSV source"))};
        let mut pool=String::new();
        let mut offsets:BTreeMap<&str,u64>=BTreeMap::new();
        let mut chunks=Vec::new();
        for map in maps {
            let mut builder=MapBuilder::memory();
            for (key,value) in map {
                let offset=if let Some(&v)=offsets.get(value.as_str()){v}else{
                    let start=u32::try_from(pool.len()).map_err(|_|invalid("value pool too large"))?;
                    let len=u32::try_from(value.len()).map_err(|_|invalid("value too long"))?;
                    let v=((start as u64)<<32)|len as u64;
                    pool.push_str(value);
                    offsets.insert(value.as_str(),v); v
                };
                builder.insert(key,offset).map_err(fst_error)?;
            }
            chunks.push(builder.into_inner().map_err(fst_error)?);
        }
        out.write_all(MAGIC)?;
        for chunk in &chunks{out.write_all(&(chunk.len() as u64).to_le_bytes())?;}
        out.write_all(&(pool.len() as u64).to_le_bytes())?;
        for chunk in &chunks{out.write_all(chunk)?;}
        out.write_all(pool.as_bytes())?;
        Ok(())
    }
    /// Compact runtime: no individual key/value allocations or TSV parsing.
    pub fn from_compact(mut input:impl Read)->io::Result<Self>{
        let mut header=[0u8;48];
        input.read_exact(&mut header)?;
        if &header[..8]!=MAGIC{return Err(invalid("unsupported dictionary format"))}
        let mut sizes=[0usize;5];
        for (i,size) in sizes.iter_mut().enumerate(){
            *size=usize::try_from(u64::from_le_bytes(header[8+i*8..16+i*8].try_into().unwrap())).map_err(|_|invalid("invalid dictionary size"))?;
        }
        let total=sizes.iter().try_fold(0usize,|a,&b|a.checked_add(b)).ok_or_else(||invalid("size overflow"))?;
        // Bound allocations for corrupt input. Current payload is orders of magnitude smaller.
        if total>512*1024*1024{return Err(invalid("packed dictionary exceeds 512 MiB"))}
        let mut bytes=Vec::new();
        input.take(total as u64+1).read_to_end(&mut bytes)?;
        if bytes.len()!=total{return Err(invalid("truncated or trailing dictionary data"))}
        let mut maps=Vec::new();
        let mut pos=0;
        for &size in &sizes[..4]{
            if size<32{return Err(invalid("truncated FST"))}
            let map=Map::new(bytes[pos..pos+size].to_vec()).map_err(fst_error)?;
            maps.push(map);pos+=size;
        }
        let pool=String::from_utf8(bytes[pos..].to_vec()).map_err(|e|invalid(e.to_string()))?;
        let maps=maps.try_into().map_err(|_|invalid("wrong map count"))?;
        Ok(Self{storage:Storage::Compact{maps,pool}})
    }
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
    #[test] fn compact_round_trip(){
        let d=Dictionary::from_reader("phonetic\tза́мак\tˈzamak\nphonetic\tзама́к\tzaˈmak\nka\tру́чка\t\nprefix\tру́чка\tру́/\n".as_bytes()).unwrap();
        let mut packed=Vec::new();
        d.write_compact(&mut packed).unwrap();
        let c=Dictionary::from_compact(packed.as_slice()).unwrap();
        for kind in [Kind::Prefix,Kind::Change,Kind::Phonetic,Kind::Ka]{
            assert_eq!(d.len(kind),c.len(kind));
            for key in ["за́мак","зама́к","замак","ру́чка","ручка"]{assert_eq!(d.get(kind,key),c.get(kind,key));}
        }
        let mut again=Vec::new();d.write_compact(&mut again).unwrap();assert_eq!(packed,again);
        assert!(Dictionary::from_compact(&packed[..packed.len()-1]).is_err());
        packed.push(0);assert!(Dictionary::from_compact(packed.as_slice()).is_err());
    }
    #[test] fn rejects_corruption() {
        for s in ["wrong\tа\tб", "prefix\t\tб", "ka\tа\t\nka\tа\t", "ka\tа"] {
            assert!(Dictionary::from_reader(s.as_bytes()).is_err());
        }
    }
}
